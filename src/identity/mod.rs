mod mode;
mod name;
mod resolve;

pub use mode::Mode;
#[cfg(test)]
pub(crate) use name::clean_display_name;
pub use resolve::{CallerEnvironment, Refusal, host_environment, resolve_caller};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    Claude { session_id: String, config_dir: String },
    Codex { thread_id: String },
    Agy { conversation_id: String },
}

impl Identity {
    pub fn kind_and_id(&self) -> (&'static str, &str) {
        match self {
            Self::Claude { session_id, .. } => ("claude", session_id),
            Self::Codex { thread_id } => ("codex", thread_id),
            Self::Agy { conversation_id } => ("agy", conversation_id),
        }
    }

    pub fn address(&self) -> String {
        let (kind, id) = self.kind_and_id();
        format!("{kind} {id}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub identity: Identity,
    pub name: Option<String>,
    pub mode: Option<Mode>,
}
