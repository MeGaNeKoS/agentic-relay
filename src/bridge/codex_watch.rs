use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::{Value, json};

use super::local_clock::local_hhmm;
use crate::transport::codex::CodexApi;

const LIMIT_KINDS: [&str; 2] = ["usageLimitExceeded", "rateLimitExceeded"];

#[derive(Default)]
pub struct Holds {
    counts: Mutex<HashMap<String, usize>>,
}

impl Holds {
    pub fn hold(&self, thread_id: &str) {
        *self.counts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry(thread_id.to_string()).or_default() += 1;
    }

    /// Returns true when no hold is left on the thread.
    pub fn release(&self, thread_id: &str) -> bool {
        let mut counts = self.counts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match counts.get_mut(thread_id) {
            Some(count) if *count > 1 => {
                *count -= 1;
                false
            }
            _ => {
                counts.remove(thread_id);
                true
            }
        }
    }

    pub fn is_held(&self, thread_id: &str) -> bool {
        self.counts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains_key(thread_id)
    }
}

/// The reply text for a turn that ended in `failed`, or `None` for any other status.
pub async fn failure_report(codex: &dyn CodexApi, turn: &Value) -> Option<String> {
    if turn.get("status").and_then(Value::as_str) != Some("failed") {
        return None;
    }
    let error = turn.get("error");
    let message = error.and_then(|error| error.get("message")).and_then(Value::as_str).unwrap_or_default();
    let kind = error.and_then(|error| error.get("codexErrorInfo")).and_then(kind_name);
    Some(match kind {
        Some(kind) if LIMIT_KINDS.contains(&kind) => match reset_time(codex).await {
            Some(time) => format!("turn ended: {}, resets {time}", words(kind)),
            None => format!("turn ended: {}", words(kind)),
        },
        Some(kind) => format!("turn ended: {}", words(kind)),
        None if message.is_empty() => "turn ended: failed".to_string(),
        None => format!("turn ended: failed: {message}"),
    })
}

fn kind_name(info: &Value) -> Option<&str> {
    match info {
        Value::String(kind) => Some(kind),
        Value::Object(fields) => fields.keys().next().map(String::as_str),
        _ => None,
    }
}

fn words(kind: &str) -> String {
    let mut spaced = String::new();
    for (index, c) in kind.chars().enumerate() {
        if c.is_uppercase() && index > 0 {
            spaced.push(' ');
        }
        spaced.extend(c.to_lowercase());
    }
    spaced
}

async fn reset_time(codex: &dyn CodexApi) -> Option<String> {
    let snapshot = match codex.call("account/rateLimits/read", json!({})).await {
        Ok(snapshot) => snapshot,
        Err(e) => {
            tracing::warn!("account/rateLimits/read for a limit reply: {e}");
            return None;
        }
    };
    local_hhmm(exhausted_reset(snapshot.get("rateLimits")?)?)
}

fn exhausted_reset(limits: &Value) -> Option<i64> {
    ["primary", "secondary"]
        .iter()
        .filter_map(|name| limits.get(*name))
        .filter_map(|window| {
            let used = window.get("usedPercent").and_then(Value::as_f64).unwrap_or(0.0);
            Some((used, window.get("resetsAt")?.as_i64()?))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, reset)| reset)
}
