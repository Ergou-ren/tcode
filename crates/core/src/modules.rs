use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    Input,
    BufferChanged,
    Tick,
    Custom,
}

#[derive(Debug, Clone)]
pub struct Event {
    pub event_type: EventType,
    pub payload: String,
    pub version: u32,
}

impl Event {
    pub fn new(event_type: EventType, payload: impl Into<String>) -> Self {
        Self {
            event_type,
            payload: payload.into(),
            version: 1,
        }
    }
}

#[derive(Debug)]
pub struct ModuleError {
    pub message: String,
}

impl ModuleError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub trait Module {
    fn id(&self) -> &str;
    fn init(&mut self) -> Result<(), ModuleError>;
    fn start(&mut self) -> Result<(), ModuleError>;
    fn stop(&mut self) -> Result<(), ModuleError>;
    fn on_event(&mut self, event: &Event);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleState {
    Registered,
    Started,
    Stopped,
}

struct ModuleEntry {
    module: Box<dyn Module>,
    state: ModuleState,
}

pub struct ModuleRegistry {
    modules: HashMap<String, ModuleEntry>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
        }
    }

    pub fn register(&mut self, module: Box<dyn Module>) -> Result<(), ModuleError> {
        let id = module.id().to_string();
        if self.modules.contains_key(&id) {
            return Err(ModuleError::new(format!("duplicate module id: {id}")));
        }
        self.modules.insert(
            id,
            ModuleEntry {
                module,
                state: ModuleState::Registered,
            },
        );
        Ok(())
    }

    pub fn start(&mut self, id: &str) -> Result<(), ModuleError> {
        let entry = self
            .modules
            .get_mut(id)
            .ok_or_else(|| ModuleError::new(format!("module not found: {id}")))?;
        entry.module.init()?;
        entry.module.start()?;
        entry.state = ModuleState::Started;
        Ok(())
    }

    pub fn stop(&mut self, id: &str) -> Result<(), ModuleError> {
        let entry = self
            .modules
            .get_mut(id)
            .ok_or_else(|| ModuleError::new(format!("module not found: {id}")))?;
        entry.module.stop()?;
        entry.state = ModuleState::Stopped;
        Ok(())
    }

    pub fn list(&self) -> Vec<(&str, ModuleState)> {
        self.modules
            .iter()
            .map(|(id, entry)| (id.as_str(), entry.state))
            .collect()
    }

    pub fn dispatch(&mut self, event: &Event) {
        for entry in self.modules.values_mut() {
            entry.module.on_event(event);
        }
    }
}

pub struct EventBus {
    queue: Vec<Event>,
}

impl EventBus {
    pub fn new() -> Self {
        Self { queue: Vec::new() }
    }

    pub fn publish(&mut self, event: Event) {
        self.queue.push(event);
    }

    pub fn drain(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.queue)
    }
}
