use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LspState {
    Stopped,
    Starting,
    Running,
    Stopping,
}

#[derive(Debug)]
pub struct LspClient {
    state: LspState,
    child: Option<Child>,
    server_cmd: String,
    stdin: Option<ChildStdin>,
    stdout: Option<BufReader<ChildStdout>>,
    next_id: u64,
    receiver: Option<Receiver<LspMessage>>,
    reader_handle: Option<JoinHandle<()>>,
    pending: VecDeque<LspMessage>,
    doc_version: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Hint,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub severity: DiagnosticSeverity,
}

pub struct DiagnosticsStore {
    items: Vec<Diagnostic>,
}

impl DiagnosticsStore {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, diagnostic: Diagnostic) {
        self.items.push(diagnostic);
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn list(&self) -> &[Diagnostic] {
        &self.items
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }
}

#[derive(Debug, Clone)]
pub struct Location {
    pub path: String,
    pub line: usize,
    pub column: usize,
}

pub struct LocationStore {
    current: Option<Location>,
}

impl LocationStore {
    pub fn new() -> Self {
        Self { current: None }
    }

    pub fn set(&mut self, location: Location) {
        self.current = Some(location);
    }

    pub fn clear(&mut self) {
        self.current = None;
    }

    pub fn get(&self) -> Option<&Location> {
        self.current.as_ref()
    }
}
impl LspClient {
    pub fn new(server_cmd: impl Into<String>) -> Self {
        Self {
            state: LspState::Stopped,
            child: None,
            server_cmd: server_cmd.into(),
            stdin: None,
            stdout: None,
            next_id: 1,
            receiver: None,
            reader_handle: None,
            pending: VecDeque::new(),
            doc_version: 1,
        }
    }

    pub fn state(&self) -> LspState {
        self.state
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.state != LspState::Stopped {
            return Err("LSP client is not stopped".to_string());
        }
        self.state = LspState::Starting;
        let mut child = Command::new(&self.server_cmd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| format!("failed to start LSP server: {err}"))?;
        let stdin = child.stdin.take().ok_or_else(|| "failed to open stdin".to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| "failed to open stdout".to_string())?;
        let (sender, receiver) = mpsc::channel();
        let reader = BufReader::new(stdout);
        let handle = std::thread::spawn(move || {
            read_loop(reader, sender);
        });
        self.stdin = Some(stdin);
        self.stdout = None;
        self.receiver = Some(receiver);
        self.reader_handle = Some(handle);
        self.child = Some(child);
        self.state = LspState::Running;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if self.state != LspState::Running {
            return Err("LSP client is not running".to_string());
        }
        self.state = LspState::Stopping;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.stdin = None;
        self.stdout = None;
        if let Some(handle) = self.reader_handle.take() {
            let _ = handle.join();
        }
        self.receiver = None;
        self.state = LspState::Stopped;
        Ok(())
    }

    pub fn initialize(&mut self, root_uri: &str) -> Result<(), String> {
        let params = InitializeParams {
            process_id: None,
            root_uri: Some(root_uri.to_string()),
            capabilities: serde_json::json!({}),
        };
        let request_id = self.request("initialize", params)?;
        let _ = self.wait_for_response(request_id, Duration::from_secs(3))?;
        Ok(())
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        let request_id = self.request("shutdown", Value::Null)?;
        if let Err(err) = self.wait_for_response(request_id, Duration::from_secs(3)) {
            if err != "EOF from LSP server" {
                return Err(err);
            }
        }
        let notification = Notification::new("exit", Value::Null)?;
        if let Err(err) = self.send_message(&notification) {
            if !err.contains("Broken pipe") {
                return Err(err);
            }
        }
        Ok(())
    }

    pub fn initialized(&mut self) -> Result<(), String> {
        let notification = Notification::new("initialized", serde_json::json!({}))?;
        self.send_message(&notification)
    }

    pub fn did_open(
        &mut self,
        uri: &str,
        language_id: &str,
        text: &str,
    ) -> Result<(), String> {
        let params = DidOpenParams {
            text_document: TextDocumentItem {
                uri: uri.to_string(),
                language_id: language_id.to_string(),
                version: self.doc_version,
                text: text.to_string(),
            },
        };
        let notification = Notification::new("textDocument/didOpen", params)?;
        self.send_message(&notification)
    }

    pub fn did_change(&mut self, uri: &str, text: &str) -> Result<(), String> {
        self.doc_version += 1;
        let params = DidChangeParams {
            text_document: VersionedTextDocumentIdentifier {
                uri: uri.to_string(),
                version: self.doc_version,
            },
            content_changes: vec![TextDocumentContentChangeEvent {
                text: text.to_string(),
            }],
        };
        let notification = Notification::new("textDocument/didChange", params)?;
        self.send_message(&notification)
    }

    pub fn did_save(&mut self, uri: &str) -> Result<(), String> {
        let params = DidSaveParams {
            text_document: TextDocumentIdentifier {
                uri: uri.to_string(),
            },
        };
        let notification = Notification::new("textDocument/didSave", params)?;
        self.send_message(&notification)
    }

    pub fn request<T: Serialize>(&mut self, method: &str, params: T) -> Result<u64, String> {
        let id = self.next_id();
        let request = Request::new(id, method, params)?;
        self.send_message(&request)?;
        Ok(id)
    }

    pub fn poll_message(&mut self) -> Option<LspMessage> {
        if let Some(msg) = self.pending.pop_front() {
            return Some(msg);
        }
        let receiver = self.receiver.as_ref()?;
        receiver.try_recv().ok()
    }

    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn send_message<T: Serialize>(&mut self, msg: &T) -> Result<(), String> {
        let json = serde_json::to_string(msg).map_err(|err| err.to_string())?;
        let content = format!("Content-Length: {}\r\n\r\n{}", json.len(), json);
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| "stdin not available".to_string())?;
        stdin
            .write_all(content.as_bytes())
            .and_then(|_| stdin.flush())
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    fn wait_for_response(&mut self, id: u64, timeout: Duration) -> Result<Value, String> {
        let receiver = self
            .receiver
            .as_ref()
            .ok_or_else(|| "receiver not available".to_string())?;
        loop {
            let msg = receiver
                .recv_timeout(timeout)
                .map_err(|_| "timeout waiting for response".to_string())?;
            match msg {
                LspMessage::Response { id: Some(resp_id), result } if resp_id == id => {
                    return Ok(result);
                }
                LspMessage::Error { id: Some(resp_id), message } if resp_id == id => {
                    return Err(message);
                }
                other => self.pending.push_back(other),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum LspMessage {
    Response { id: Option<u64>, result: Value },
    Error { id: Option<u64>, message: String },
    Notification { method: String, params: Value },
}

fn read_loop(mut stdout: BufReader<ChildStdout>, sender: Sender<LspMessage>) {
    loop {
        let msg = read_message(&mut stdout);
        match msg {
            Ok(value) => {
                let parsed = parse_message(value);
                if sender.send(parsed).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn parse_message(value: Value) -> LspMessage {
    let method = value.get("method").and_then(|v| v.as_str()).map(|s| s.to_string());
    let id = value.get("id").and_then(|v| v.as_u64());
    if let Some(method) = method {
        let params = value.get("params").cloned().unwrap_or(Value::Null);
        return LspMessage::Notification { method, params };
    }
    if let Some(err) = value.get("error") {
        let message = err
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown error")
            .to_string();
        return LspMessage::Error { id, message };
    }
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    LspMessage::Response { id, result }
}

fn read_message(stdout: &mut BufReader<ChildStdout>) -> Result<Value, String> {
    let mut content_length = None;
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = stdout.read_line(&mut line).map_err(|e| e.to_string())?;
        if bytes == 0 {
            return Err("EOF from LSP server".to_string());
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("Content-Length:") {
            content_length = value.trim().parse::<usize>().ok();
        }
    }
    let len = content_length.ok_or_else(|| "missing Content-Length".to_string())?;
    let mut buf = vec![0u8; len];
    stdout.read_exact(&mut buf).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_slice(&buf).map_err(|e| e.to_string())?;
    Ok(value)
}

#[derive(Debug, Serialize, Deserialize)]
struct Request<T> {
    jsonrpc: &'static str,
    id: u64,
    method: String,
    params: T,
}

impl<T: Serialize> Request<T> {
    fn new(id: u64, method: &str, params: T) -> Result<Self, String> {
        Ok(Self {
            jsonrpc: "2.0",
            id,
            method: method.to_string(),
            params,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Notification<T> {
    jsonrpc: &'static str,
    method: String,
    params: T,
}

impl<T: Serialize> Notification<T> {
    fn new(method: &str, params: T) -> Result<Self, String> {
        Ok(Self {
            jsonrpc: "2.0",
            method: method.to_string(),
            params,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct InitializeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    process_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root_uri: Option<String>,
    capabilities: Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct DidOpenParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentItem,
}

#[derive(Debug, Serialize, Deserialize)]
struct TextDocumentItem {
    uri: String,
    #[serde(rename = "languageId")]
    language_id: String,
    version: i32,
    text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct DidChangeParams {
    #[serde(rename = "textDocument")]
    text_document: VersionedTextDocumentIdentifier,
    #[serde(rename = "contentChanges")]
    content_changes: Vec<TextDocumentContentChangeEvent>,
}

#[derive(Debug, Serialize, Deserialize)]
struct VersionedTextDocumentIdentifier {
    uri: String,
    version: i32,
}

#[derive(Debug, Serialize, Deserialize)]
struct TextDocumentContentChangeEvent {
    text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct DidSaveParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentIdentifier,
}

#[derive(Debug, Serialize, Deserialize)]
struct TextDocumentIdentifier {
    uri: String,
}
