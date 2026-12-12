use serde::{Deserialize, Serialize};

use crate::outcome::Outcome;

pub const READY: &str = "true";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryMode {
    #[default]
    Default,
    Steer,
    Queue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Candidate {
    Claude {
        pid: u32,
        session_id: String,
        config_dir: String,
    },
    Codex {
        thread_id: String,
    },
    Agy {
        conversation_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    CodexName {
        name: String,
        cwd: String,
    },
    CodexId {
        thread_id: String,
    },
    Claude {
        session_id: String,
        config_dir: String,
    },
    Agy {
        id_or_title: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Request {
    Ask {
        caller_candidates: Vec<Candidate>,
        target: Target,
        text: String,
        wait: u16,
    },
    Send {
        message_id: String,
        caller_candidates: Vec<Candidate>,
        target: Target,
        text: String,
    },
    Reply {
        message_id: String,
        caller_candidates: Vec<Candidate>,
        text: String,
        in_reply_to: String,
        #[serde(default)]
        background: bool,
    },
    AskWithMode {
        caller_candidates: Vec<Candidate>,
        target: Target,
        text: String,
        wait: u16,
        mode: DeliveryMode,
    },
    SendWithMode {
        message_id: String,
        caller_candidates: Vec<Candidate>,
        target: Target,
        text: String,
        mode: DeliveryMode,
    },
    ReplyWithMode {
        message_id: String,
        caller_candidates: Vec<Candidate>,
        text: String,
        in_reply_to: String,
        #[serde(default)]
        background: bool,
        mode: DeliveryMode,
    },
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Response {
    Accepted {
        message_id: String,
    },
    Delivered {
        message_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    Failed {
        message_id: String,
        reason: String,
    },
    MayNotHaveLanded {
        message_id: String,
        reason: String,
    },
}

impl Response {
    pub fn from_outcome(message_id: String, outcome: Outcome) -> Self {
        match outcome {
            Outcome::Delivered { note } => Self::Delivered { message_id, note },
            Outcome::Failed(reason) => Self::Failed { message_id, reason },
            Outcome::MayNotHaveLanded(reason) => Self::MayNotHaveLanded { message_id, reason },
        }
    }
}

#[cfg(test)]
#[path = "tests/protocol/mod.rs"]
mod tests;
