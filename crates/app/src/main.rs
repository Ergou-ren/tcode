use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use ide_core::lsp::{
    Diagnostic, DiagnosticSeverity, DiagnosticsStore, LspClient, Location, LocationStore,
    LspMessage,
};
use ide_core::modules::{Event as ModuleEvent, EventBus, EventType, Module, ModuleError, ModuleRegistry};
use ide_core::Buffer;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Terminal;
use serde_json::Value;
use tree_sitter::{Node, Parser};

struct EditorBuffer {
    path: Option<PathBuf>,
    buffer: Buffer,
    dirty: bool,
}

struct TreeNode {
    name: String,
    path: PathBuf,
    is_dir: bool,
    expanded: bool,
    children: Vec<TreeNode>,
}

struct FlatEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    expanded: bool,
    depth: usize,
    is_parent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    Insert,
    Visual,
    Command,
    TreeFilter,
}

struct LogModule {
    id: &'static str,
    events_seen: usize,
}

impl LogModule {
    fn new(id: &'static str) -> Self {
        Self {
            id,
            events_seen: 0,
        }
    }
}

impl Module for LogModule {
    fn id(&self) -> &str {
        self.id
    }

    fn init(&mut self) -> Result<(), ModuleError> {
        Ok(())
    }

    fn start(&mut self) -> Result<(), ModuleError> {
        Ok(())
    }

    fn stop(&mut self) -> Result<(), ModuleError> {
        Ok(())
    }

    fn on_event(&mut self, _event: &ModuleEvent) {
        self.events_seen += 1;
    }
}

#[derive(Debug, Clone, Copy)]
struct KeyBinding {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl KeyBinding {
    fn matches(&self, key: &KeyEvent) -> bool {
        if self.modifiers == KeyModifiers::NONE {
            key.code == self.code
        } else {
            key.code == self.code && key.modifiers.contains(self.modifiers)
        }
    }
}

struct Keymap {
    command_palette: KeyBinding,
}

impl Keymap {
    fn load() -> Self {
        let mut keymap = Self::default();
        if let Ok(contents) = fs::read_to_string("keymap.conf") {
            for line in contents.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((key, value)) = line.split_once('=') {
                    if key.trim() == "command_palette" {
                        if let Some(binding) = parse_keybinding(value.trim()) {
                            keymap.command_palette = binding;
                        }
                    }
                }
            }
        }
        keymap
    }
}

impl Default for Keymap {
    fn default() -> Self {
        Self {
            command_palette: KeyBinding {
                code: KeyCode::Char(':'),
                modifiers: KeyModifiers::NONE,
            },
        }
    }
}

fn parse_keybinding(input: &str) -> Option<KeyBinding> {
    let mut modifiers = KeyModifiers::NONE;
    let mut key_part: Option<&str> = None;
    for part in input.split('+') {
        let part = part.trim();
        if part.eq_ignore_ascii_case("ctrl") || part.eq_ignore_ascii_case("control") {
            modifiers |= KeyModifiers::CONTROL;
        } else if part.eq_ignore_ascii_case("alt") {
            modifiers |= KeyModifiers::ALT;
        } else if part.eq_ignore_ascii_case("shift") {
            modifiers |= KeyModifiers::SHIFT;
        } else if !part.is_empty() {
            key_part = Some(part);
        }
    }

    let key = match key_part? {
        "Esc" => KeyCode::Esc,
        "Enter" => KeyCode::Enter,
        "Backspace" => KeyCode::Backspace,
        "Left" => KeyCode::Left,
        "Right" => KeyCode::Right,
        "Up" => KeyCode::Up,
        "Down" => KeyCode::Down,
        ":" => KeyCode::Char(':'),
        value if value.len() == 1 => {
            let ch = value.chars().next()?;
            KeyCode::Char(ch)
        }
        _ => return None,
    };

    Some(KeyBinding {
        code: key,
        modifiers,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LanguageKind {
    Rust,
    Python,
    C,
    Cpp,
}

impl LanguageKind {
    fn from_path(path: &PathBuf) -> Option<Self> {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("rs") => Some(Self::Rust),
            Some("py") => Some(Self::Python),
            Some("c") => Some(Self::C),
            Some("h") => Some(Self::C),
            Some("cpp") | Some("cc") | Some("cxx") | Some("hpp") | Some("hh") | Some("hxx") => {
                Some(Self::Cpp)
            }
            _ => None,
        }
    }

    fn ts_language(&self) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::C => tree_sitter_c::LANGUAGE.into(),
            Self::Cpp => tree_sitter_cpp::LANGUAGE.into(),
        }
    }

    fn comment_kinds(&self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["line_comment", "block_comment"],
            Self::Python => &["comment"],
            Self::C => &["comment"],
            Self::Cpp => &["comment"],
        }
    }

    fn string_kinds(&self) -> &'static [&'static str] {
        match self {
            Self::Rust => &[
                "string_literal",
                "raw_string_literal",
                "byte_string_literal",
                "raw_byte_string_literal",
                "char_literal",
            ],
            Self::Python => &["string", "string_literal"],
            Self::C => &["string_literal", "char_literal"],
            Self::Cpp => &["string_literal", "raw_string_literal", "char_literal"],
        }
    }

    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Self::Rust => &[
                "as", "async", "await", "break", "const", "continue", "crate", "else", "enum",
                "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
                "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
                "super", "trait", "true", "type", "unsafe", "use", "where", "while",
            ],
            Self::Python => &[
                "and", "as", "assert", "break", "class", "continue", "def", "del", "elif",
                "else", "except", "False", "finally", "for", "from", "global", "if", "import",
                "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise",
                "return", "True", "try", "while", "with", "yield",
            ],
            Self::C => &[
                "auto", "break", "case", "char", "const", "continue", "default", "do", "double",
                "else", "enum", "extern", "float", "for", "goto", "if", "inline", "int", "long",
                "register", "restrict", "return", "short", "signed", "sizeof", "static",
                "struct", "switch", "typedef", "union", "unsigned", "void", "volatile", "while",
            ],
            Self::Cpp => &[
                "alignas", "alignof", "and", "and_eq", "asm", "auto", "bitand", "bitor", "bool",
                "break", "case", "catch", "char", "char8_t", "char16_t", "char32_t", "class",
                "compl", "concept", "const", "consteval", "constexpr", "constinit",
                "const_cast", "continue", "co_await", "co_return", "co_yield", "decltype",
                "default", "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit",
                "export", "extern", "false", "float", "for", "friend", "goto", "if", "inline",
                "int", "long", "mutable", "namespace", "new", "noexcept", "not", "not_eq",
                "nullptr", "operator", "or", "or_eq", "private", "protected", "public",
                "register", "reinterpret_cast", "requires", "return", "short", "signed",
                "sizeof", "static", "static_assert", "static_cast", "struct", "switch",
                "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid",
                "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "wchar_t",
                "while", "xor", "xor_eq",
            ],
        }
    }

    fn builtins(&self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["Option", "Result", "String", "Vec", "usize", "isize", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "bool"],
            Self::Python => &["print", "len", "range", "str", "int", "float", "list", "dict", "set", "tuple"],
            Self::C => &["printf", "scanf", "malloc", "free", "size_t"],
            Self::Cpp => &["std", "cout", "cin", "cerr", "endl", "string", "vector", "map", "unordered_map"],
        }
    }

    fn lsp_language_id(&self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::C => "c",
            Self::Cpp => "cpp",
        }
    }
}

fn lsp_server_for_language(language: LanguageKind) -> Option<&'static str> {
    match language {
        LanguageKind::Rust => Some("rust-analyzer"),
        LanguageKind::C | LanguageKind::Cpp => Some("clangd"),
        LanguageKind::Python => None,
    }
}

fn file_uri(path: &Path) -> String {
    let abs = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf());
    let mut s = abs.to_string_lossy().to_string();
    if !s.starts_with('/') {
        s = format!("/{}", s);
    }
    format!("file://{}", s)
}

fn find_project_root(path: &Path) -> Option<PathBuf> {
    let mut current = path.parent();
    let mut found = None;
    while let Some(dir) = current {
        if dir.join("Cargo.toml").exists() {
            found = Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    found
}

fn buffer_label(path: Option<&PathBuf>, dirty: bool) -> String {
    let name = match path.and_then(|p| p.file_name()).and_then(|p| p.to_str()) {
        Some(name) => name.to_string(),
        None => "untitled".to_string(),
    };
    if dirty {
        format!("{name}*")
    } else {
        name
    }
}

fn build_buffer_bar(buffers: &[EditorBuffer], current: usize) -> String {
    let mut parts = Vec::new();
    for (idx, buf) in buffers.iter().enumerate() {
        let label = buffer_label(buf.path.as_ref(), buf.dirty);
        if idx == current {
            parts.push(format!("[{label}]"));
        } else {
            parts.push(label);
        }
    }
    parts.join(" ")
}

fn current_language(buf: &EditorBuffer) -> Option<LanguageKind> {
    buf.path.as_ref().and_then(LanguageKind::from_path)
}

fn parse_diagnostics(params: &Value) -> Vec<Diagnostic> {
    let mut items = Vec::new();
    let diags = params.get("diagnostics").and_then(|v| v.as_array());
    let Some(diags) = diags else { return items; };
    for diag in diags {
        let message = diag
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("diagnostic")
            .to_string();
        let range = diag.get("range");
        let start = range.and_then(|r| r.get("start"));
        let line = start.and_then(|s| s.get("line")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let column = start
            .and_then(|s| s.get("character"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let severity = match diag.get("severity").and_then(|v| v.as_u64()) {
            Some(1) => DiagnosticSeverity::Error,
            Some(2) => DiagnosticSeverity::Warning,
            Some(3) => DiagnosticSeverity::Info,
            Some(4) => DiagnosticSeverity::Hint,
            _ => DiagnosticSeverity::Info,
        };
        items.push(Diagnostic {
            message,
            line,
            column,
            severity,
        });
    }
    items
}

fn parse_location(value: &Value) -> Option<Location> {
    let loc = if value.is_array() {
        value.as_array().and_then(|arr| arr.first()).cloned()
    } else if value.is_object() {
        Some(value.clone())
    } else {
        None
    }?;
    let uri = loc.get("uri").and_then(|v| v.as_str()).unwrap_or("");
    let path = uri.strip_prefix("file://").unwrap_or(uri);
    let range = loc.get("range");
    let start = range.and_then(|r| r.get("start"));
    let line = start.and_then(|s| s.get("line")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let column = start
        .and_then(|s| s.get("character"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    Some(Location {
        path: path.to_string(),
        line,
        column,
    })
}

fn build_diagnostics_view(diags: &[Diagnostic], selected: usize) -> Text<'static> {
    if diags.is_empty() {
        return Text::from("no diagnostics");
    }
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Diagnostics",
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
    )));
    for (idx, diag) in diags.iter().enumerate() {
        let prefix = if idx == selected { "> " } else { "  " };
        let sev = match diag.severity {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Warning => "warn",
            DiagnosticSeverity::Info => "info",
            DiagnosticSeverity::Hint => "hint",
        };
        let line = format!(
            "{prefix}{}:{} [{}] {}",
            diag.line + 1,
            diag.column + 1,
            sev,
            diag.message
        );
        let style = if idx == selected {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(line, style)));
    }
    Text::from(lines)
}

fn build_modules_view(
    modules: &[(String, ide_core::modules::ModuleState)],
    selected: usize,
) -> Text<'static> {
    if modules.is_empty() {
        return Text::from("no modules");
    }
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Modules",
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
    )));
    for (idx, (id, state)) in modules.iter().enumerate() {
        let prefix = if idx == selected { "> " } else { "  " };
        let state_str = format!("{state:?}");
        let line = format!("{prefix}{id} [{state_str}]");
        let style = if idx == selected {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(line, style)));
    }
    Text::from(lines)
}

fn build_file_tree_view(entries: &[FlatEntry], selected: usize) -> Text<'static> {
    if entries.is_empty() {
        return Text::from("no files");
    }
    let mut lines = Vec::new();
    for (idx, entry) in entries.iter().enumerate() {
        let prefix = if idx == selected { "> " } else { "  " };
        let indent = "  ".repeat(entry.depth);
        let indicator = if entry.is_dir {
            if entry.expanded {
                "- "
            } else {
                "+ "
            }
        } else {
            "  "
        };
        let name = if entry.is_dir {
            format!("{}/", entry.name)
        } else {
            entry.name.clone()
        };
        let line = format!("{prefix}{indent}{indicator}{name}");
        let style = if idx == selected {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(line, style)));
    }
    Text::from(lines)
}

fn build_buffers_view(buffers: &[EditorBuffer], selected: usize) -> Text<'static> {
    if buffers.is_empty() {
        return Text::from("no buffers");
    }
    let mut lines = Vec::new();
    let total = buffers.len();
    let index = selected.min(total.saturating_sub(1)) + 1;
    lines.push(Line::from(Span::styled(
        format!("Buffers ({index}/{total})"),
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
    )));
    for (idx, buf) in buffers.iter().enumerate() {
        let prefix = if idx == selected { "> " } else { "  " };
        let label = buffer_label(buf.path.as_ref(), buf.dirty);
        let line = format!("{prefix}{label}");
        let style = if idx == selected {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(line, style)));
    }
    Text::from(lines)
}

fn list_directory_nodes(root: &Path, show_hidden: bool) -> io::Result<Vec<TreeNode>> {
    let mut items = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry
            .file_name()
            .to_str()
            .unwrap_or("unknown")
            .to_string();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let is_dir = path.is_dir();
        items.push(TreeNode {
            name,
            path,
            is_dir,
            expanded: false,
            children: Vec::new(),
        });
    }
    items.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.cmp(&b.name),
    });
    Ok(items)
}

fn load_children(node: &mut TreeNode, show_hidden: bool) -> io::Result<()> {
    if !node.is_dir {
        return Ok(());
    }
    if node.children.is_empty() {
        node.children = list_directory_nodes(&node.path, show_hidden)?;
    }
    Ok(())
}

fn flatten_tree(
    root: &Path,
    nodes: &[TreeNode],
    filter: Option<&str>,
) -> Vec<FlatEntry> {
    let mut entries = Vec::new();
    if let Some(parent) = root.parent() {
        entries.push(FlatEntry {
            name: "..".to_string(),
            path: parent.to_path_buf(),
            is_dir: true,
            expanded: false,
            depth: 0,
            is_parent: true,
        });
    }
    let filter = filter.map(|f| f.to_ascii_lowercase());
    for node in nodes {
        flatten_node(node, 0, filter.as_deref(), &mut entries);
    }
    entries
}

fn flatten_node(
    node: &TreeNode,
    depth: usize,
    filter: Option<&str>,
    out: &mut Vec<FlatEntry>,
) -> bool {
    let mut matched = true;
    if let Some(filter) = filter {
        matched = node.name.to_ascii_lowercase().contains(filter);
    }
    let mut child_matched = false;
    if node.is_dir && node.expanded {
        for child in &node.children {
            if flatten_node(child, depth + 1, filter, out) {
                child_matched = true;
            }
        }
    }
    let include = filter.is_none() || matched || child_matched;
    if include {
        out.push(FlatEntry {
            name: node.name.clone(),
            path: node.path.clone(),
            is_dir: node.is_dir,
            expanded: node.expanded,
            depth,
            is_parent: false,
        });
    }
    include
}

fn find_node_mut<'a>(nodes: &'a mut [TreeNode], path: &Path) -> Option<&'a mut TreeNode> {
    for node in nodes {
        if node.path == path {
            return Some(node);
        }
        if node.is_dir {
            if let Some(found) = find_node_mut(&mut node.children, path) {
                return Some(found);
            }
        }
    }
    None
}

fn find_flat_index(entries: &[FlatEntry], path: &Path) -> Option<usize> {
    entries.iter().position(|entry| entry.path == path)
}

#[derive(Debug, Clone)]
struct HighlightRange {
    start: usize,
    end: usize,
    style: Style,
}

fn render_buffer<'a>(
    text: &'a str,
    parser: &mut Parser,
    language: Option<LanguageKind>,
) -> Text<'a> {
    let Some(language) = language else {
        return Text::from(text.to_string());
    };

    let ts_language = language.ts_language();
    let _ = parser.set_language(&ts_language);
    let Some(tree) = parser.parse(text, None) else {
        return Text::from(text.to_string());
    };

    let mut ranges = Vec::new();
    collect_highlights(tree.root_node(), language, &mut ranges);
    let keyword_ranges = collect_keyword_ranges(text, language, &ranges);
    ranges.extend(keyword_ranges);
    if ranges.is_empty() {
        return Text::from(text.to_string());
    }
    ranges.sort_by_key(|range| range.start);
    let lines = apply_highlights(text, &ranges);
    Text::from(lines)
}

fn collect_highlights(node: Node, language: LanguageKind, ranges: &mut Vec<HighlightRange>) {
    let kind = node.kind();
    if language.comment_kinds().contains(&kind) {
        ranges.push(HighlightRange {
            start: node.start_byte(),
            end: node.end_byte(),
            style: Style::default().fg(Color::DarkGray),
        });
        return;
    }
    if language.string_kinds().contains(&kind) {
        ranges.push(HighlightRange {
            start: node.start_byte(),
            end: node.end_byte(),
            style: Style::default().fg(Color::Green),
        });
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_highlights(child, language, ranges);
    }
}

fn collect_keyword_ranges(
    text: &str,
    language: LanguageKind,
    excluded: &[HighlightRange],
) -> Vec<HighlightRange> {
    let keywords = language.keywords();
    let builtins = language.builtins();
    if keywords.is_empty() && builtins.is_empty() {
        return Vec::new();
    }

    let mut ranges = Vec::new();
    let mut i = 0usize;
    let mut excluded_idx = 0usize;
    let mut excluded_sorted = excluded.to_vec();
    excluded_sorted.sort_by_key(|range| range.start);

    let bytes = text.as_bytes();
    while i < bytes.len() {
        let ch = bytes[i];
        if is_word_start(ch) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_word_continue(bytes[i]) {
                i += 1;
            }
            let end = i;
            while excluded_idx < excluded_sorted.len()
                && excluded_sorted[excluded_idx].end <= start
            {
                excluded_idx += 1;
            }
            let overlaps = excluded_idx < excluded_sorted.len()
                && excluded_sorted[excluded_idx].start < end
                && excluded_sorted[excluded_idx].end > start;
            if overlaps {
                continue;
            }

            if let Some(word) = text.get(start..end) {
                if keywords.iter().any(|&kw| kw == word) {
                    ranges.push(HighlightRange {
                        start,
                        end,
                        style: Style::default().fg(Color::Blue),
                    });
                } else if builtins.iter().any(|&kw| kw == word) {
                    ranges.push(HighlightRange {
                        start,
                        end,
                        style: Style::default().fg(Color::Cyan),
                    });
                }
            }
            continue;
        }
        i += 1;
    }

    ranges
}

fn is_word_start(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphabetic()
}

fn is_word_continue(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphanumeric()
}

fn apply_highlights<'a>(text: &'a str, ranges: &[HighlightRange]) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    let mut offset = 0usize;
    let mut range_index = 0usize;

    for line in text.split('\n') {
        let line_start = offset;
        let line_end = offset + line.len();

        while range_index < ranges.len() && ranges[range_index].end <= line_start {
            range_index += 1;
        }

        let mut spans = Vec::new();
        let mut pos = line_start;
        let mut idx = range_index;

        while idx < ranges.len() && ranges[idx].start < line_end {
            let start = ranges[idx].start.max(line_start);
            let end = ranges[idx].end.min(line_end);

            if start > pos {
                spans.push(Span::raw(&text[pos..start]));
            }

            spans.push(Span::styled(&text[start..end], ranges[idx].style));
            pos = end;
            idx += 1;
        }

        if pos < line_end {
            spans.push(Span::raw(&text[pos..line_end]));
        }

        lines.push(Line::from(spans));
        offset = line_end + 1;
    }

    lines
}

struct TermGuard;

impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, cursor::Show);
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("fatal: {err}");
    }
}

fn run() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;
    let _term_guard = TermGuard;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut args = std::env::args().skip(1);
    let input_path = args.next().map(PathBuf::from);
    let mut tree_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut initial_path: Option<PathBuf> = None;
    let initial_buffer = match input_path.as_ref() {
        Some(path) if path.exists() && path.is_dir() => {
            tree_root = path.to_path_buf();
            Buffer::from_text("")
        }
        Some(path) => {
            initial_path = Some(path.to_path_buf());
            if path.exists() {
                match Buffer::from_file(path) {
                    Ok(buf) => buf,
                    Err(err) => {
                        eprintln!("failed to open {path:?}: {err}");
                        Buffer::from_text("")
                    }
                }
            } else {
                Buffer::from_text("")
            }
        }
        None => Buffer::from_text(""),
    };
    if let Some(path) = initial_path.as_ref().and_then(|p| p.parent()) {
        tree_root = path.to_path_buf();
    }
    let mut buffers = vec![EditorBuffer {
        path: initial_path,
        buffer: initial_buffer,
        dirty: false,
    }];
    let mut current_idx: usize = 0;
    let mut parser = Parser::new();
    let keymap = Keymap::load();
    let mut registry = ModuleRegistry::new();
    let mut event_bus = EventBus::new();
    if let Err(err) = registry.register(Box::new(LogModule::new("log"))) {
        eprintln!("module register error: {}", err.message);
    } else if let Err(err) = registry.start("log") {
        eprintln!("module start error: {}", err.message);
    }
    let tick_rate = Duration::from_millis(50);
    let min_redraw = Duration::from_millis(33);
    let mut last_event = String::from("none");
    let mut event_count: u64 = 0;
    let mut mode = Mode::Normal;
    let mut command_input = String::new();
    let mut command_history: Vec<String> = Vec::new();
    let mut history_index: Option<usize> = None;
    let mut exit_requested = false;
    let mut lsp_client: Option<LspClient> = None;
    let mut lsp_language: Option<LanguageKind> = None;
    let mut diagnostics = DiagnosticsStore::new();
    let mut location = LocationStore::new();
    let mut pending_goto: Option<u64> = None;
    let mut show_diagnostics = false;
    let mut diag_selected: usize = 0;
    let mut show_modules = false;
    let mut module_selected: usize = 0;
    let mut show_buffers = false;
    let mut buffer_selected: usize = 0;
    let mut show_file_tree = true;
    let mut tree_focus = false;
    let mut tree_show_hidden = false;
    let mut tree_filter: Option<String> = None;
    let mut tree_filter_input = String::new();
    let mut tree_filter_prev: Option<String> = None;
    let mut tree_nodes = list_directory_nodes(&tree_root, tree_show_hidden).unwrap_or_default();
    let mut tree_entries = flatten_tree(&tree_root, &tree_nodes, tree_filter.as_deref());
    let mut tree_selected: usize = 0;
    let mut diag_prefix: Option<char> = None;
    let mut leader_prefix: Option<char> = None;
    let initial_language = current_language(&buffers[current_idx]);
    if let (Some(path), Some(lang)) = (buffers[current_idx].path.as_ref(), initial_language) {
        if let Some(server) = lsp_server_for_language(lang) {
            let mut client = LspClient::new(server);
            match client.start() {
                Ok(()) => {
                    let root = find_project_root(path)
                        .or_else(|| path.parent().map(|d| d.to_path_buf()))
                        .map(|p| format!("file://{}", p.to_string_lossy()))
                        .unwrap_or_else(|| "file://.".to_string());
                    match client.initialize(&root) {
                        Ok(()) => {
                            let mut warning: Option<String> = None;
                            if let Err(err) = client.initialized() {
                                warning = Some(format!("init notify: {err}"));
                            }
                            let uri = file_uri(path);
                            let text = buffers[current_idx].buffer.as_text();
                            if let Err(err) = client.did_open(&uri, lang.lsp_language_id(), &text) {
                                warning = Some(format!("didOpen: {err}"));
                            }
                            if let Some(warn) = warning {
                                last_event = format!("lsp started: {server} (warn: {warn})");
                            } else {
                                last_event = format!("lsp started: {server}");
                            }
                            lsp_language = Some(lang);
                            lsp_client = Some(client);
                        }
                        Err(err) => {
                            last_event = format!("lsp init error: {err}");
                        }
                    }
                }
                Err(err) => {
                    last_event = format!("lsp start error: {err}");
                }
            }
        }
    }

    let mut dirty = true;
    let mut last_redraw = std::time::Instant::now() - min_redraw;
    loop {
        if dirty && last_redraw.elapsed() >= min_redraw {
            let text = buffers[current_idx].buffer.as_text();
            let rendered = if buffers[current_idx].buffer.is_large() {
                Text::from(text.clone())
            } else {
                render_buffer(&text, &mut parser, current_language(&buffers[current_idx]))
            };
            terminal.draw(|frame| {
                let area = frame.area();
                let block = Block::default()
                    .title("M1-1: Editor View (press 'q' to quit)")
                    .borders(Borders::ALL);
                let inner = block.inner(area);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0), Constraint::Length(1)])
                .split(inner);
            frame.render_widget(block, area);
            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(if show_file_tree { 24 } else { 0 }),
                    Constraint::Min(0),
                ])
                .split(chunks[0]);

            if show_file_tree {
                let base_title = if tree_focus { "Files *" } else { "Files" };
                let tree_title = if let Some(filter) = tree_filter.as_ref() {
                    if filter.is_empty() {
                        base_title.to_string()
                    } else {
                        format!("{base_title} [filter: {filter}]")
                    }
                } else {
                    base_title.to_string()
                };
                let tree_block = Block::default().title(tree_title).borders(Borders::RIGHT);
                let tree_inner = tree_block.inner(main_chunks[0]);
                frame.render_widget(tree_block, main_chunks[0]);
                let tree = build_file_tree_view(&tree_entries, tree_selected);
                frame.render_widget(Paragraph::new(tree), tree_inner);
            }

            let right_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(5),
                    Constraint::Min(0),
                ])
                .split(main_chunks[1]);

            let buffer_bar = build_buffer_bar(&buffers, current_idx);
            let buffer_rule = "-".repeat(right_chunks[0].width as usize);
            let buffer_text = Text::from(vec![
                Line::from(buffer_bar),
                Line::from(buffer_rule),
            ]);
            frame.render_widget(Paragraph::new(buffer_text), right_chunks[0]);

            let cmd_line = if mode == Mode::Command {
                format!("cmd: {command_input}")
            } else if mode == Mode::TreeFilter {
                format!("filter: {tree_filter_input}")
            } else {
                "cmd: (none)".to_string()
            };
            let info_rule = "-".repeat(right_chunks[1].width as usize);
            let info_lines = vec![
                Line::from(format!("mode: {:?} | input log: {event_count} events", mode)),
                Line::from(format!("last: {last_event}")),
                Line::from(cmd_line),
                Line::from(info_rule),
            ];
            frame.render_widget(Paragraph::new(Text::from(info_lines)), right_chunks[1]);

            if show_buffers {
                let buffer_lines = build_buffers_view(&buffers, buffer_selected);
                frame.render_widget(Paragraph::new(buffer_lines), right_chunks[2]);
            } else if show_modules {
                let mut entries: Vec<(String, ide_core::modules::ModuleState)> = registry
                    .list()
                    .into_iter()
                    .map(|(id, state)| (id.to_string(), state))
                    .collect();
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                let module_lines = build_modules_view(&entries, module_selected);
                frame.render_widget(Paragraph::new(module_lines), right_chunks[2]);
            } else if show_diagnostics {
                let diag_lines = build_diagnostics_view(diagnostics.list(), diag_selected);
                frame.render_widget(Paragraph::new(diag_lines), right_chunks[2]);
            } else {
                frame.render_widget(Paragraph::new(rendered.clone()), right_chunks[2]);
            }
            let (row, col) = buffers[current_idx].buffer.cursor();
            let loc_label = location
                .get()
                .map(|loc| format!("goto:{}:{}:{}", loc.path, loc.line + 1, loc.column + 1))
                .unwrap_or_else(|| "goto:-".to_string());
            let large_label = if buffers[current_idx].buffer.is_large() {
                "large"
            } else {
                "normal"
            };
            let file_label = buffer_label(
                buffers[current_idx].path.as_ref(),
                buffers[current_idx].dirty,
            );
            let mode_style = match mode {
                Mode::Normal => Style::default().fg(Color::Blue),
                Mode::Insert => Style::default().fg(Color::Green),
                Mode::Visual => Style::default().fg(Color::Yellow),
                Mode::Command => Style::default().fg(Color::Magenta),
                Mode::TreeFilter => Style::default().fg(Color::Cyan),
            };
            let diag_style = if diagnostics.count() > 0 {
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            let tree_state = if tree_focus { "tree:focus" } else { "tree:off" };
            let status_line = Line::from(vec![
                Span::raw(" "),
                Span::raw(file_label),
                Span::raw("  |  "),
                Span::raw(format!("{}:{}", row + 1, col + 1)),
                Span::raw("  |  "),
                Span::styled(format!("{:?}", mode), mode_style),
                Span::raw("  |  "),
                Span::styled(format!("diags:{}", diagnostics.count()), diag_style),
                Span::raw("  |  "),
                Span::raw(loc_label),
                Span::raw("  |  "),
                Span::raw(large_label),
                Span::raw("  |  "),
                Span::raw(tree_state),
                Span::raw(" "),
            ]);
            frame.render_widget(Paragraph::new(status_line), chunks[1]);

            let (row, col) = buffers[current_idx].buffer.cursor();
            let editor_area = right_chunks[2];
            let max_x = editor_area.x.saturating_add(editor_area.width.saturating_sub(1));
            let max_y = editor_area.y.saturating_add(editor_area.height.saturating_sub(1));
            let x = editor_area.x.saturating_add(col as u16).min(max_x);
            let y = editor_area.y.saturating_add(row as u16).min(max_y);
            if !show_diagnostics && !show_modules && !show_buffers && !tree_focus {
                frame.set_cursor_position((x, y));
            }
            })?;
            last_redraw = std::time::Instant::now();
            dirty = false;
        }

        if event::poll(tick_rate)? {
            match event::read()? {
                Event::Key(key) => {
                    event_count += 1;
                    last_event = format!("key={:?} modifiers={:?}", key.code, key.modifiers);
                    event_bus.publish(ModuleEvent::new(EventType::Input, last_event.clone()));
                    dirty = true;
                    let mut buffer_changed = false;
                    if mode == Mode::TreeFilter {
                        match key.code {
                            KeyCode::Esc => {
                                tree_filter = tree_filter_prev.take();
                                tree_entries = flatten_tree(
                                    &tree_root,
                                    &tree_nodes,
                                    tree_filter.as_deref(),
                                );
                                tree_selected = tree_selected.min(tree_entries.len().saturating_sub(1));
                                tree_filter_input.clear();
                                mode = Mode::Normal;
                                leader_prefix = None;
                            }
                            KeyCode::Enter => {
                                tree_filter = if tree_filter_input.trim().is_empty() {
                                    None
                                } else {
                                    Some(tree_filter_input.trim().to_string())
                                };
                                tree_entries = flatten_tree(
                                    &tree_root,
                                    &tree_nodes,
                                    tree_filter.as_deref(),
                                );
                                tree_selected = tree_selected.min(tree_entries.len().saturating_sub(1));
                                tree_filter_input.clear();
                                tree_filter_prev = None;
                                mode = Mode::Normal;
                                leader_prefix = None;
                            }
                            KeyCode::Backspace => {
                                tree_filter_input.pop();
                                tree_filter = if tree_filter_input.trim().is_empty() {
                                    None
                                } else {
                                    Some(tree_filter_input.trim().to_string())
                                };
                                tree_entries = flatten_tree(
                                    &tree_root,
                                    &tree_nodes,
                                    tree_filter.as_deref(),
                                );
                                tree_selected = tree_selected.min(tree_entries.len().saturating_sub(1));
                            }
                            KeyCode::Char(ch)
                                if !key.modifiers.contains(KeyModifiers::CONTROL)
                                    && !key.modifiers.contains(KeyModifiers::ALT) =>
                            {
                                tree_filter_input.push(ch);
                                tree_filter = if tree_filter_input.trim().is_empty() {
                                    None
                                } else {
                                    Some(tree_filter_input.trim().to_string())
                                };
                                tree_entries = flatten_tree(
                                    &tree_root,
                                    &tree_nodes,
                                    tree_filter.as_deref(),
                                );
                                tree_selected = tree_selected.min(tree_entries.len().saturating_sub(1));
                            }
                            _ => {}
                        }
                        continue;
                    }
                    if mode == Mode::Command {
                        match key.code {
                            KeyCode::Esc => {
                                mode = Mode::Normal;
                                command_input.clear();
                                leader_prefix = None;
                                history_index = None;
                            }
                            KeyCode::Enter => {
                                let cmd = command_input.trim();
                                let mut cmd_parts = cmd.split_whitespace();
                                let command = cmd_parts.next().unwrap_or("");
                                let mut next_mode = Mode::Normal;
                                if !cmd.is_empty() {
                                    command_history.push(cmd.to_string());
                                }
                                match command {
                                    "q" => exit_requested = true,
                                    "w" => {
                                        let path = buffers[current_idx].path.clone();
                                        match path {
                                            Some(path) => {
                                                let result = {
                                                    let entry = &mut buffers[current_idx];
                                                    entry.buffer.write_to_file(&path)
                                                };
                                                match result {
                                                    Ok(()) => {
                                                        buffers[current_idx].dirty = false;
                                                        last_event = format!("saved: {path:?}");
                                                    }
                                                    Err(err) => last_event = format!("save error: {err}"),
                                                }
                                            }
                                            None => last_event = "no file path to save".to_string(),
                                        }
                                    }
                                    "wq" => {
                                        let path = buffers[current_idx].path.clone();
                                        match path {
                                            Some(path) => {
                                                let result = {
                                                    let entry = &mut buffers[current_idx];
                                                    entry.buffer.write_to_file(&path)
                                                };
                                                match result {
                                                    Ok(()) => {
                                                        buffers[current_idx].dirty = false;
                                                        exit_requested = true;
                                                    }
                                                    Err(err) => last_event = format!("save error: {err}"),
                                                }
                                            }
                                            None => last_event = "no file path to save".to_string(),
                                        }
                                    }
                                    "e" => {
                                        let path = buffers[current_idx].path.clone();
                                        match path {
                                            Some(path) => match Buffer::from_file(&path) {
                                                Ok(buf) => {
                                                    let entry = &mut buffers[current_idx];
                                                    entry.buffer = buf;
                                                    entry.dirty = false;
                                                    last_event = format!("opened: {path:?}");
                                                }
                                                Err(err) => last_event = format!("open error: {err}"),
                                            },
                                            None => last_event = "no file path to open".to_string(),
                                        }
                                    }
                                    "lspstart" => {
                                        if lsp_client.is_some() {
                                            last_event = "lsp already running".to_string();
                                            continue;
                                        }
                                        let language = current_language(&buffers[current_idx]);
                                        match language.and_then(lsp_server_for_language) {
                                            Some(server) => {
                                                let mut client = LspClient::new(server);
                                                match client.start() {
                                                    Ok(()) => {
                                                        let root = buffers[current_idx]
                                                            .path
                                                            .as_ref()
                                                            .and_then(|p| find_project_root(p))
                                                            .or_else(|| {
                                                                buffers[current_idx]
                                                                    .path
                                                                    .as_ref()
                                                                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                                                            })
                                                            .map(|p| format!("file://{}", p.to_string_lossy()))
                                                            .unwrap_or_else(|| "file://.".to_string());
                                                        match client.initialize(&root) {
                                                            Ok(()) => {
                                        let mut warning: Option<String> = None;
                                        if let Err(err) = client.initialized() {
                                            warning = Some(format!("init notify: {err}"));
                                        }
                                        if let (Some(path), Some(lang)) =
                                            (buffers[current_idx].path.as_ref(), language)
                                        {
                                            let uri = file_uri(path);
                                            let text = buffers[current_idx].buffer.as_text();
                                            if let Err(err) =
                                                client.did_open(&uri, lang.lsp_language_id(), &text)
                                            {
                                                warning = Some(format!("didOpen: {err}"));
                                            }
                                        }
                                        if let Some(warn) = warning {
                                            last_event = format!("lsp started: {server} (warn: {warn})");
                                        } else {
                                            last_event = format!("lsp started: {server}");
                                        }
                                        lsp_language = language;
                                        lsp_client = Some(client);
                                    }
                                    Err(err) => {
                                        last_event = format!("lsp init error: {err}");
                                                            }
                                                        }
                                                    }
                                                    Err(err) => last_event = format!("lsp start error: {err}"),
                                                }
                                            }
                                            None => {
                                                last_event = "lsp unsupported for current file".to_string();
                                            }
                                        }
                                    }
                                    "lspstop" => {
                                        if let Some(client) = lsp_client.as_mut() {
                                            let shutdown_error = client.shutdown().err();
                                            match client.stop() {
                                                Ok(()) => {
                                            if let Some(err) = shutdown_error {
                                                last_event = format!("lsp shutdown error: {err}");
                                            } else {
                                                last_event = "lsp stopped".to_string();
                                            }
                                            lsp_client = None;
                                            lsp_language = None;
                                        }
                                        Err(err) => last_event = format!("lsp stop error: {err}"),
                                    }
                                } else {
                                    last_event = "lsp not running".to_string();
                                        }
                                    }
                                    "diagadd" => {
                                        let (row, col) = buffers[current_idx].buffer.cursor();
                                        diagnostics.add(Diagnostic {
                                            message: "sample diagnostic".to_string(),
                                            line: row,
                                            column: col,
                                            severity: DiagnosticSeverity::Warning,
                                        });
                                        diag_selected = diag_selected.min(diagnostics.count().saturating_sub(1));
                                        last_event = "diagnostic added".to_string();
                                    }
                                    "diagclear" => {
                                        diagnostics.clear();
                                        diag_selected = 0;
                                        last_event = "diagnostics cleared".to_string();
                                    }
                                    "diaglist" => {
                                        show_diagnostics = true;
                                        show_modules = false;
                                        show_buffers = false;
                                        diag_selected = diag_selected.min(diagnostics.count().saturating_sub(1));
                                        last_event = "diagnostics opened".to_string();
                                    }
                                    "diagclose" => {
                                        show_diagnostics = false;
                                        last_event = "diagnostics closed".to_string();
                                    }
                                    "diagnext" => {
                                        if diagnostics.count() > 0 {
                                            diag_selected = (diag_selected + 1).min(diagnostics.count() - 1);
                                        }
                                        last_event = "diagnostic next".to_string();
                                    }
                                    "diagprev" => {
                                        if diag_selected > 0 {
                                            diag_selected -= 1;
                                        }
                                        last_event = "diagnostic prev".to_string();
                                    }
                                    "diagopen" => {
                                        if let Some(diag) = diagnostics.list().get(diag_selected) {
                                            buffers[current_idx]
                                                .buffer
                                                .set_cursor(diag.line, diag.column);
                                            show_diagnostics = false;
                                            last_event = "diagnostic opened".to_string();
                                        }
                                    }
                                    "modulelist" => {
                                        show_modules = true;
                                        show_diagnostics = false;
                                        show_buffers = false;
                                        module_selected = module_selected.min(registry.list().len().saturating_sub(1));
                                        last_event = "modules opened".to_string();
                                    }
                                    "moduleclose" => {
                                        show_modules = false;
                                        last_event = "modules closed".to_string();
                                    }
                                    "modulenext" => {
                                        let count = registry.list().len();
                                        if count > 0 {
                                            module_selected = (module_selected + 1).min(count - 1);
                                        }
                                        last_event = "module next".to_string();
                                    }
                                    "moduleprev" => {
                                        if module_selected > 0 {
                                            module_selected -= 1;
                                        }
                                        last_event = "module prev".to_string();
                                    }
                                    "moduletoggle" => {
                                        let entry = registry
                                            .list()
                                            .get(module_selected)
                                            .map(|(id, state)| (id.to_string(), *state));
                                        if let Some((id, state)) = entry {
                                            let result = match state {
                                                ide_core::modules::ModuleState::Started => {
                                                    registry.stop(&id)
                                                }
                                                _ => registry.start(&id),
                                            };
                                            match result {
                                                Ok(()) => {
                                                    last_event = format!("module toggled: {id}");
                                                }
                                                Err(err) => {
                                                    last_event = format!("module error: {}", err.message);
                                                }
                                            }
                                        }
                                    }
                                    "treeopen" => {
                                        show_file_tree = true;
                                        if let Ok(entries) =
                                            list_directory_nodes(&tree_root, tree_show_hidden)
                                        {
                                            tree_nodes = entries;
                                            tree_entries = flatten_tree(
                                                &tree_root,
                                                &tree_nodes,
                                                tree_filter.as_deref(),
                                            );
                                            tree_selected =
                                                tree_selected.min(tree_entries.len().saturating_sub(1));
                                        }
                                        last_event = "file tree opened".to_string();
                                    }
                                    "treeclose" => {
                                        show_file_tree = false;
                                        tree_focus = false;
                                        last_event = "file tree closed".to_string();
                                    }
                                    "treetoggle" => {
                                        show_file_tree = !show_file_tree;
                                        if show_file_tree {
                                            if let Ok(entries) =
                                                list_directory_nodes(&tree_root, tree_show_hidden)
                                            {
                                                tree_nodes = entries;
                                                tree_entries = flatten_tree(
                                                    &tree_root,
                                                    &tree_nodes,
                                                    tree_filter.as_deref(),
                                                );
                                                tree_selected = tree_selected
                                                    .min(tree_entries.len().saturating_sub(1));
                                            }
                                            last_event = "file tree opened".to_string();
                                        } else {
                                            tree_focus = false;
                                            last_event = "file tree closed".to_string();
                                        }
                                    }
                                    "treehidden" => {
                                        tree_show_hidden = !tree_show_hidden;
                                        if let Ok(entries) =
                                            list_directory_nodes(&tree_root, tree_show_hidden)
                                        {
                                            tree_nodes = entries;
                                            tree_entries = flatten_tree(
                                                &tree_root,
                                                &tree_nodes,
                                                tree_filter.as_deref(),
                                            );
                                            tree_selected = tree_selected
                                                .min(tree_entries.len().saturating_sub(1));
                                        }
                                        last_event = if tree_show_hidden {
                                            "tree hidden: on".to_string()
                                        } else {
                                            "tree hidden: off".to_string()
                                        };
                                    }
                                    "treefilter" => {
                                        let keyword = cmd_parts.collect::<Vec<_>>().join(" ");
                                        if keyword.is_empty() {
                                            tree_filter_prev = tree_filter.clone();
                                            tree_filter_input =
                                                tree_filter.clone().unwrap_or_default();
                                            next_mode = Mode::TreeFilter;
                                            last_event = "tree filter input".to_string();
                                        } else {
                                            tree_filter = Some(keyword);
                                            tree_entries = flatten_tree(
                                                &tree_root,
                                                &tree_nodes,
                                                tree_filter.as_deref(),
                                            );
                                            tree_selected = tree_selected
                                                .min(tree_entries.len().saturating_sub(1));
                                            last_event = "tree filter set".to_string();
                                        }
                                    }
                                    "treeclear" => {
                                        tree_filter = None;
                                        tree_entries = flatten_tree(
                                            &tree_root,
                                            &tree_nodes,
                                            tree_filter.as_deref(),
                                        );
                                        tree_selected = tree_selected
                                            .min(tree_entries.len().saturating_sub(1));
                                        last_event = "tree filter cleared".to_string();
                                    }
                                    "buflist" => {
                                        show_buffers = true;
                                        show_modules = false;
                                        show_diagnostics = false;
                                        buffer_selected = current_idx.min(buffers.len().saturating_sub(1));
                                        last_event = "buffers opened".to_string();
                                    }
                                    "bufclose" => {
                                        if !buffers.is_empty() {
                                            buffers.remove(current_idx);
                                            if buffers.is_empty() {
                                                buffers.push(EditorBuffer {
                                                    path: None,
                                                    buffer: Buffer::from_text(""),
                                                    dirty: false,
                                                });
                                                current_idx = 0;
                                            } else if current_idx >= buffers.len() {
                                                current_idx = buffers.len() - 1;
                                            }
                                            buffer_selected = current_idx;
                                        }
                                        last_event = "buffer closed".to_string();
                                    }
                                    "buftoggle" => {
                                        show_buffers = !show_buffers;
                                        if show_buffers {
                                            buffer_selected = current_idx.min(buffers.len().saturating_sub(1));
                                            show_modules = false;
                                            show_diagnostics = false;
                                            last_event = "buffers opened".to_string();
                                        } else {
                                            last_event = "buffers closed".to_string();
                                        }
                                    }
                                    "gotodef" => {
                                        let Some(client) = lsp_client.as_mut() else {
                                            last_event = "lsp not running".to_string();
                                            continue;
                                        };
                                        let Some(path) = buffers[current_idx].path.as_ref() else {
                                            last_event = "no file path".to_string();
                                            continue;
                                        };
                                        let buffer = &buffers[current_idx].buffer;
                                        let params = serde_json::json!({
                                            "textDocument": { "uri": file_uri(path) },
                                            "position": { "line": buffer.cursor().0, "character": buffer.cursor().1 }
                                        });
                                        match client.request("textDocument/definition", params) {
                                            Ok(id) => {
                                                pending_goto = Some(id);
                                                last_event = "goto request sent".to_string();
                                            }
                                            Err(err) => last_event = format!("goto request error: {err}"),
                                        }
                                    }
                                    "gotoclear" => {
                                        location.clear();
                                        last_event = "goto cleared".to_string();
                                    }
                                    "bopen" => {
                                        let Some(path_str) = cmd_parts.next() else {
                                            last_event = "bopen requires a path".to_string();
                                            command_input.clear();
                                            mode = Mode::Normal;
                                            continue;
                                        };
                                        let target_path = PathBuf::from(path_str);
                                        match Buffer::from_file(&target_path) {
                                            Ok(buf) => {
                                                if let Some(existing_idx) = buffers
                                                    .iter()
                                                    .position(|entry| entry.path.as_ref() == Some(&target_path))
                                                {
                                                    buffers[existing_idx].buffer = buf;
                                                    buffers[existing_idx].dirty = false;
                                                    current_idx = existing_idx;
                                                } else {
                                                    buffers.push(EditorBuffer {
                                                        path: Some(target_path.clone()),
                                                        buffer: buf,
                                                        dirty: false,
                                                    });
                                                    current_idx = buffers.len() - 1;
                                                }
                                                buffer_selected = current_idx;
                                                last_event = format!("buffer opened: {target_path:?}");
                                            }
                                            Err(err) => {
                                                last_event = format!("bopen error: {err}");
                                            }
                                        }
                                    }
                                    "bnew" => {
                                        buffers.push(EditorBuffer {
                                            path: None,
                                            buffer: Buffer::from_text(""),
                                            dirty: false,
                                        });
                                        current_idx = buffers.len() - 1;
                                        buffer_selected = current_idx;
                                        last_event = "buffer created".to_string();
                                    }
                                    "bnext" => {
                                        if !buffers.is_empty() {
                                            current_idx = (current_idx + 1) % buffers.len();
                                            buffer_selected = current_idx;
                                            last_event = "buffer next".to_string();
                                        }
                                    }
                                    "bprev" => {
                                        if !buffers.is_empty() {
                                            current_idx = (current_idx + buffers.len() - 1) % buffers.len();
                                            buffer_selected = current_idx;
                                            last_event = "buffer prev".to_string();
                                        }
                                    }
                                    "" => {}
                                    _ => last_event = format!("unknown cmd: {cmd}"),
                                }
                                command_input.clear();
                                mode = next_mode;
                                leader_prefix = None;
                                history_index = None;
                            }
                            KeyCode::Backspace => {
                                command_input.pop();
                            }
                            KeyCode::Up => {
                                if command_history.is_empty() {
                                    continue;
                                }
                                let next_index = match history_index {
                                    Some(idx) => idx.saturating_sub(1),
                                    None => command_history.len() - 1,
                                };
                                history_index = Some(next_index);
                                command_input = command_history[next_index].clone();
                            }
                            KeyCode::Down => {
                                let Some(idx) = history_index else {
                                    continue;
                                };
                                if idx + 1 >= command_history.len() {
                                    history_index = None;
                                    command_input.clear();
                                } else {
                                    let next_index = idx + 1;
                                    history_index = Some(next_index);
                                    command_input = command_history[next_index].clone();
                                }
                            }
                            KeyCode::Char(ch)
                                if !key.modifiers.contains(KeyModifiers::CONTROL)
                                    && !key.modifiers.contains(KeyModifiers::ALT) =>
                            {
                                command_input.push(ch);
                            }
                            _ => {}
                        }
                        if exit_requested {
                            break;
                        }
                        continue;
                    }

                    if key.code == KeyCode::Char('q')
                        && key.modifiers.contains(KeyModifiers::CONTROL)
                    {
                        break;
                    }

                    if mode == Mode::Normal && keymap.command_palette.matches(&key) {
                        mode = Mode::Command;
                        command_input.clear();
                        last_event = "enter command palette".to_string();
                        leader_prefix = None;
                        continue;
                    }

                    match key.code {
                        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            let path = buffers[current_idx].path.clone();
                            match path {
                                Some(path) => {
                                    let result = {
                                        let entry = &mut buffers[current_idx];
                                        entry.buffer.write_to_file(&path)
                                    };
                                    match result {
                                        Ok(()) => {
                                            buffers[current_idx].dirty = false;
                                            if let (Some(client), Some(lang)) =
                                                (lsp_client.as_mut(), lsp_language)
                                            {
                                                if Some(lang) == current_language(&buffers[current_idx]) {
                                                    let uri = file_uri(&path);
                                                    if let Err(err) = client.did_save(&uri) {
                                                        last_event =
                                                            format!("saved (lsp save err: {err})");
                                                    } else {
                                                        last_event = format!("saved: {path:?}");
                                                    }
                                                } else {
                                                    last_event = format!("saved: {path:?}");
                                                }
                                            } else {
                                                last_event = format!("saved: {path:?}");
                                            }
                                        }
                                        Err(err) => last_event = format!("save error: {err}"),
                                    }
                                }
                                None => last_event = "no file path to save".to_string(),
                            }
                        }
                        KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            let path = buffers[current_idx].path.clone();
                            match path {
                                Some(path) => match Buffer::from_file(&path) {
                                    Ok(buf) => {
                                        let entry = &mut buffers[current_idx];
                                        entry.buffer = buf;
                                        entry.dirty = false;
                                        last_event = format!("opened: {path:?}");
                                    }
                                    Err(err) => last_event = format!("open error: {err}"),
                                },
                                None => last_event = "no file path to open".to_string(),
                            }
                        }
                        KeyCode::Esc => {
                            mode = Mode::Normal;
                            leader_prefix = None;
                        }
                        _ => match mode {
                            Mode::Normal => {
                                if let KeyCode::Char(ch) = key.code {
                                    if leader_prefix.is_some() && ch != 'e' && ch != ' ' {
                                        leader_prefix = None;
                                    }
                                    if diag_prefix.is_some()
                                        && ch != 'd'
                                        && ch != 'b'
                                        && ch != '['
                                        && ch != ']'
                                    {
                                        diag_prefix = None;
                                    }
                                }
                                match key.code {
                                    KeyCode::Char(' ') => {
                                        leader_prefix = Some(' ');
                                    }
                                    KeyCode::Char('e') if leader_prefix == Some(' ') => {
                                        if !show_file_tree {
                                            show_file_tree = true;
                                            if let Ok(entries) =
                                                list_directory_nodes(&tree_root, tree_show_hidden)
                                            {
                                                tree_nodes = entries;
                                                tree_entries = flatten_tree(
                                                    &tree_root,
                                                    &tree_nodes,
                                                    tree_filter.as_deref(),
                                                );
                                                tree_selected = tree_selected
                                                    .min(tree_entries.len().saturating_sub(1));
                                            }
                                            tree_focus = true;
                                            last_event = "tree focus on".to_string();
                                        } else {
                                            tree_focus = !tree_focus;
                                            last_event = if tree_focus {
                                                "tree focus on".to_string()
                                            } else {
                                                "tree focus off".to_string()
                                            };
                                        }
                                        leader_prefix = None;
                                    }
                                    KeyCode::Char('e') if tree_focus && show_file_tree => {
                                        tree_focus = false;
                                        leader_prefix = None;
                                        last_event = "tree focus off".to_string();
                                    }
                                    KeyCode::Char('[') => {
                                        diag_prefix = Some('[');
                                    }
                                    KeyCode::Char(']') => {
                                        diag_prefix = Some(']');
                                    }
                                    KeyCode::Char('d') if diag_prefix == Some(']') => {
                                        if diagnostics.count() > 0 {
                                            diag_selected =
                                                (diag_selected + 1).min(diagnostics.count() - 1);
                                            if let Some(diag) =
                                                diagnostics.list().get(diag_selected)
                                            {
                                                buffers[current_idx]
                                                    .buffer
                                                    .set_cursor(diag.line, diag.column);
                                                show_diagnostics = false;
                                            }
                                        }
                                        diag_prefix = None;
                                    }
                                    KeyCode::Char('d') if diag_prefix == Some('[') => {
                                        if diag_selected > 0 {
                                            diag_selected -= 1;
                                            if let Some(diag) =
                                                diagnostics.list().get(diag_selected)
                                            {
                                                buffers[current_idx]
                                                    .buffer
                                                    .set_cursor(diag.line, diag.column);
                                                show_diagnostics = false;
                                            }
                                        }
                                        diag_prefix = None;
                                    }
                                    KeyCode::Char('b') if diag_prefix == Some(']') => {
                                        if !buffers.is_empty() {
                                            current_idx = (current_idx + 1) % buffers.len();
                                            buffer_selected = current_idx;
                                            last_event = "buffer next".to_string();
                                        }
                                        diag_prefix = None;
                                    }
                                    KeyCode::Char('b') if diag_prefix == Some('[') => {
                                        if !buffers.is_empty() {
                                            current_idx =
                                                (current_idx + buffers.len() - 1) % buffers.len();
                                            buffer_selected = current_idx;
                                            last_event = "buffer prev".to_string();
                                        }
                                        diag_prefix = None;
                                    }
                                    KeyCode::Char('q') => break,
                                    KeyCode::Char('i') => mode = Mode::Insert,
                                    KeyCode::Char('v') => mode = Mode::Visual,
                                    KeyCode::Char('j') if show_diagnostics => {
                                        if diagnostics.count() > 0 {
                                            diag_selected =
                                                (diag_selected + 1).min(diagnostics.count() - 1);
                                        }
                                    }
                                    KeyCode::Char('j') if show_modules => {
                                        let count = registry.list().len();
                                        if count > 0 {
                                            module_selected = (module_selected + 1).min(count - 1);
                                        }
                                    }
                                    KeyCode::Char('j') if show_buffers => {
                                        if !buffers.is_empty() {
                                            buffer_selected = (buffer_selected + 1) % buffers.len();
                                        }
                                    }
                                    KeyCode::Char('j')
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if !tree_entries.is_empty() {
                                            tree_selected = (tree_selected + 1) % tree_entries.len();
                                        }
                                    }
                                    KeyCode::Char('k') if show_diagnostics => {
                                        if diag_selected > 0 {
                                            diag_selected -= 1;
                                        }
                                    }
                                    KeyCode::Char('k') if show_modules => {
                                        if module_selected > 0 {
                                            module_selected -= 1;
                                        }
                                    }
                                    KeyCode::Char('k') if show_buffers => {
                                        if !buffers.is_empty() {
                                            buffer_selected =
                                                (buffer_selected + buffers.len() - 1) % buffers.len();
                                        }
                                    }
                                    KeyCode::Char('k')
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if !tree_entries.is_empty() {
                                            tree_selected =
                                                (tree_selected + tree_entries.len() - 1)
                                                    % tree_entries.len();
                                        }
                                    }
                                    KeyCode::Char('l')
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if let Some(entry) = tree_entries.get(tree_selected) {
                                            if entry.is_dir && !entry.is_parent {
                                                let path = entry.path.clone();
                                                if let Some(node) = find_node_mut(&mut tree_nodes, &path) {
                                                    if !node.expanded {
                                                        let _ = load_children(node, tree_show_hidden);
                                                    }
                                                    node.expanded = !node.expanded;
                                                    tree_entries = flatten_tree(
                                                        &tree_root,
                                                        &tree_nodes,
                                                        tree_filter.as_deref(),
                                                    );
                                                    if let Some(idx) = find_flat_index(&tree_entries, &path)
                                                    {
                                                        tree_selected = idx;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    KeyCode::Right
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if let Some(entry) = tree_entries.get(tree_selected) {
                                            if entry.is_dir && !entry.is_parent {
                                                let path = entry.path.clone();
                                                if let Some(node) = find_node_mut(&mut tree_nodes, &path) {
                                                    if !node.expanded {
                                                        let _ = load_children(node, tree_show_hidden);
                                                    }
                                                    node.expanded = true;
                                                    tree_entries = flatten_tree(
                                                        &tree_root,
                                                        &tree_nodes,
                                                        tree_filter.as_deref(),
                                                    );
                                                    if let Some(idx) = find_flat_index(&tree_entries, &path)
                                                    {
                                                        tree_selected = idx;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    KeyCode::Char('h')
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if let Some(entry) = tree_entries.get(tree_selected) {
                                            if entry.is_dir && !entry.is_parent {
                                                let path = entry.path.clone();
                                                if let Some(node) = find_node_mut(&mut tree_nodes, &path) {
                                                    if node.expanded {
                                                        node.expanded = false;
                                                        tree_entries = flatten_tree(
                                                            &tree_root,
                                                            &tree_nodes,
                                                            tree_filter.as_deref(),
                                                        );
                                                        if let Some(idx) =
                                                            find_flat_index(&tree_entries, &path)
                                                        {
                                                            tree_selected = idx;
                                                        }
                                                        continue;
                                                    }
                                                }
                                            }
                                        }
                                        if let Some(parent) = tree_root.parent() {
                                            tree_root = parent.to_path_buf();
                                            if let Ok(entries) = list_directory_nodes(
                                                &tree_root,
                                                tree_show_hidden,
                                            ) {
                                                tree_nodes = entries;
                                                tree_entries = flatten_tree(
                                                    &tree_root,
                                                    &tree_nodes,
                                                    tree_filter.as_deref(),
                                                );
                                                tree_selected = 0;
                                                last_event =
                                                    format!("tree root: {}", tree_root.display());
                                            }
                                        }
                                    }
                                    KeyCode::Left
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if let Some(parent) = tree_root.parent() {
                                            tree_root = parent.to_path_buf();
                                            if let Ok(entries) = list_directory_nodes(
                                                &tree_root,
                                                tree_show_hidden,
                                            ) {
                                                tree_nodes = entries;
                                                tree_entries = flatten_tree(
                                                    &tree_root,
                                                    &tree_nodes,
                                                    tree_filter.as_deref(),
                                                );
                                                tree_selected = 0;
                                                last_event =
                                                    format!("tree root: {}", tree_root.display());
                                            }
                                        }
                                    }
                                    KeyCode::Char('h')
                                        if !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && !tree_focus =>
                                    {
                                        buffers[current_idx].buffer.move_left();
                                    }
                                    KeyCode::Char('j')
                                        if !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && !tree_focus =>
                                    {
                                        buffers[current_idx].buffer.move_down();
                                    }
                                    KeyCode::Char('k')
                                        if !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && !tree_focus =>
                                    {
                                        buffers[current_idx].buffer.move_up();
                                    }
                                    KeyCode::Char('l')
                                        if !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && !tree_focus =>
                                    {
                                        buffers[current_idx].buffer.move_right();
                                    }
                                    KeyCode::Enter if show_diagnostics => {
                                        if let Some(diag) = diagnostics.list().get(diag_selected) {
                                            buffers[current_idx]
                                                .buffer
                                                .set_cursor(diag.line, diag.column);
                                            show_diagnostics = false;
                                        }
                                    }
                                    KeyCode::Enter if show_modules => {
                                        let entry = registry
                                            .list()
                                            .get(module_selected)
                                            .map(|(id, state)| (id.to_string(), *state));
                                        if let Some((id, state)) = entry {
                                            let result = match state {
                                                ide_core::modules::ModuleState::Started => {
                                                    registry.stop(&id)
                                                }
                                                _ => registry.start(&id),
                                            };
                                            if let Err(err) = result {
                                                last_event =
                                                    format!("module error: {}", err.message);
                                            }
                                        }
                                    }
                                    KeyCode::Enter if show_buffers => {
                                        if buffer_selected < buffers.len() {
                                            current_idx = buffer_selected;
                                            show_buffers = false;
                                        }
                                    }
                                    KeyCode::Enter
                                        if show_file_tree
                                            && !show_buffers
                                            && !show_diagnostics
                                            && !show_modules
                                            && tree_focus =>
                                    {
                                        if let Some(entry) = tree_entries.get(tree_selected) {
                                            if entry.is_parent || entry.is_dir {
                                                tree_root = entry.path.clone();
                                                if let Ok(entries) =
                                                    list_directory_nodes(&tree_root, tree_show_hidden)
                                                {
                                                    tree_nodes = entries;
                                                    tree_entries = flatten_tree(
                                                        &tree_root,
                                                        &tree_nodes,
                                                        tree_filter.as_deref(),
                                                    );
                                                    tree_selected = 0;
                                                    last_event =
                                                        format!("tree root: {}", tree_root.display());
                                                } else {
                                                    last_event = "tree read error".to_string();
                                                }
                                            } else {
                                                let target_path = entry.path.clone();
                                                match Buffer::from_file(&target_path) {
                                                    Ok(buf) => {
                                                        if let Some(existing_idx) = buffers
                                                            .iter()
                                                            .position(|entry| {
                                                                entry.path.as_ref()
                                                                    == Some(&target_path)
                                                            })
                                                        {
                                                            buffers[existing_idx].buffer = buf;
                                                            buffers[existing_idx].dirty = false;
                                                            current_idx = existing_idx;
                                                        } else {
                                                            buffers.push(EditorBuffer {
                                                                path: Some(target_path.clone()),
                                                                buffer: buf,
                                                                dirty: false,
                                                            });
                                                            current_idx = buffers.len() - 1;
                                                        }
                                                        buffer_selected = current_idx;
                                                        last_event = format!(
                                                            "buffer opened: {target_path:?}"
                                                        );
                                                    }
                                                    Err(err) => {
                                                        last_event = format!("open error: {err}");
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    KeyCode::Left => buffers[current_idx].buffer.move_left(),
                                    KeyCode::Right => buffers[current_idx].buffer.move_right(),
                                    KeyCode::Up => buffers[current_idx].buffer.move_up(),
                                    KeyCode::Down => buffers[current_idx].buffer.move_down(),
                                    _ => {}
                                }
                            }
                            Mode::Insert => match key.code {
                                KeyCode::Enter => {
                                    buffers[current_idx].buffer.insert_char('\n');
                                    buffer_changed = true;
                                }
                                KeyCode::Backspace => {
                                    buffers[current_idx].buffer.backspace();
                                    buffer_changed = true;
                                }
                                KeyCode::Left => buffers[current_idx].buffer.move_left(),
                                KeyCode::Right => buffers[current_idx].buffer.move_right(),
                                KeyCode::Up => buffers[current_idx].buffer.move_up(),
                                KeyCode::Down => buffers[current_idx].buffer.move_down(),
                                KeyCode::Char(ch)
                                    if !key.modifiers.contains(KeyModifiers::CONTROL)
                                        && !key.modifiers.contains(KeyModifiers::ALT) =>
                                {
                                    buffers[current_idx].buffer.insert_char(ch);
                                    buffer_changed = true;
                                }
                                _ => {}
                            },
                            Mode::Visual => match key.code {
                                KeyCode::Char('v') => mode = Mode::Normal,
                                KeyCode::Left => buffers[current_idx].buffer.move_left(),
                                KeyCode::Right => buffers[current_idx].buffer.move_right(),
                                KeyCode::Up => buffers[current_idx].buffer.move_up(),
                                KeyCode::Down => buffers[current_idx].buffer.move_down(),
                                _ => {}
                            },
                            Mode::Command => {}
                            Mode::TreeFilter => {}
                        },
                    }

                    if buffer_changed {
                        buffers[current_idx].dirty = true;
                        if let (Some(client), Some(path), Some(lang)) = (
                            lsp_client.as_mut(),
                            buffers[current_idx].path.as_ref(),
                            lsp_language,
                        ) {
                            if Some(lang) == current_language(&buffers[current_idx]) {
                                if !buffers[current_idx].buffer.is_large() {
                                    let uri = file_uri(path);
                                    let text = buffers[current_idx].buffer.as_text();
                                    if let Err(err) = client.did_change(&uri, &text) {
                                        last_event = format!("lsp didChange error: {err}");
                                    }
                                }
                            }
                        }
                    }
                }
                Event::Resize(cols, rows) => {
                    event_count += 1;
                    last_event = format!("resize {cols}x{rows}");
                    event_bus.publish(ModuleEvent::new(EventType::Custom, last_event.clone()));
                    dirty = true;
                }
                Event::Mouse(mouse) => {
                    event_count += 1;
                    last_event = format!("mouse={:?}", mouse.kind);
                    event_bus.publish(ModuleEvent::new(EventType::Custom, last_event.clone()));
                    dirty = true;
                }
                _ => {}
            }
        }

        for event in event_bus.drain() {
            registry.dispatch(&event);
        }

        if let Some(client) = lsp_client.as_mut() {
            let mut reopen_doc: Option<(String, String, String)> = None;
            while let Some(msg) = client.poll_message() {
                match msg {
                    LspMessage::Notification { method, params } => {
                        if method == "textDocument/publishDiagnostics" {
                            diagnostics.clear();
                            for diag in parse_diagnostics(&params) {
                                diagnostics.add(diag);
                            }
                            dirty = true;
                        }
                    }
                    LspMessage::Response { id: Some(resp_id), result } => {
                        if pending_goto == Some(resp_id) {
                            if let Some(loc) = parse_location(&result) {
                                let target_path = PathBuf::from(&loc.path);
                                match Buffer::from_file(&target_path) {
                                    Ok(buf) => {
                                        if let Some(existing_idx) = buffers
                                            .iter()
                                            .position(|entry| entry.path.as_ref() == Some(&target_path))
                                        {
                                            buffers[existing_idx].buffer = buf;
                                            buffers[existing_idx].dirty = false;
                                            current_idx = existing_idx;
                                        } else {
                                            buffers.push(EditorBuffer {
                                                path: Some(target_path.clone()),
                                                buffer: buf,
                                                dirty: false,
                                            });
                                            current_idx = buffers.len() - 1;
                                        }
                                        buffer_selected = current_idx;
                                        buffers[current_idx]
                                            .buffer
                                            .set_cursor(loc.line, loc.column);
                                        location.set(loc);
                                        last_event = "goto resolved".to_string();
                                        if let (Some(path), Some(lang), Some(active_lang)) = (
                                            buffers[current_idx].path.as_ref(),
                                            current_language(&buffers[current_idx]),
                                            lsp_language,
                                        ) {
                                            if Some(active_lang) == Some(lang) {
                                                reopen_doc = Some((
                                                    file_uri(path),
                                                    lang.lsp_language_id().to_string(),
                                                    buffers[current_idx].buffer.as_text(),
                                                ));
                                            }
                                        }
                                    }
                                    Err(err) => {
                                        last_event = format!("goto open error: {err}");
                                    }
                                }
                            } else {
                                last_event = "goto not found".to_string();
                            }
                            pending_goto = None;
                            dirty = true;
                        }
                    }
                    LspMessage::Error { id: Some(resp_id), message } => {
                        if pending_goto == Some(resp_id) {
                            last_event = format!("goto error: {message}");
                            pending_goto = None;
                            dirty = true;
                        }
                    }
                    _ => {}
                }
            }
            if let Some((uri, lang_id, text)) = reopen_doc {
                let _ = client.did_open(&uri, &lang_id, &text);
            }
        }
    }

    Ok(())
}
