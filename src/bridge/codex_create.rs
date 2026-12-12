use std::time::Duration;

use serde_json::{Value, json};

use super::codex_deliver::user_input;
use super::codex_resolve::NameMap;
use crate::outcome::Outcome;
use crate::transport::codex::{CallError, CodexApi};

pub struct Created {
    pub outcome: Outcome,
    pub thread_id: Option<String>,
    pub turn_id: Option<String>,
}

impl Created {
    fn failed(outcome: Outcome) -> Self {
        Self { outcome, thread_id: None, turn_id: None }
    }
}

/// Starts a thread, delivers into it, then names it once the daemon announces the
/// turn: before that the rollout can still be empty and naming fails. Naming comes last: a named
/// thread with no turn stays on disk unlisted, where a later by-name send can't
/// find it, while an unnamed thread with no turn leaves nothing behind.
pub async fn create_and_deliver(
    codex: &dyn CodexApi,
    names: &NameMap,
    naming_wait: Duration,
    name: &str,
    cwd: &str,
    message: (&str, &str),
    register: impl FnOnce(&str) -> anyhow::Result<()>,
) -> Created {
    let started = match codex.call("thread/start", json!({"cwd": cwd})).await {
        Ok(started) => started,
        Err(CallError::Lost(reason)) => {
            return Created::failed(Outcome::may_not_have_landed(format!(
                "thread/start got no answer ({reason}); an unnamed thread may exist and nothing was sent to it"
            )));
        }
        Err(e) => return Created::failed(Outcome::failed(e.to_string())),
    };
    let Some(thread_id) = started.pointer("/thread/id").and_then(Value::as_str) else {
        return Created::failed(Outcome::failed("thread/start answered with no thread id"));
    };

    if let Err(e) = register(thread_id) {
        return Created::failed(Outcome::failed(format!("{e:#}")));
    }
    let (outcome, turn_id) = deliver_then_name(codex, names, naming_wait, thread_id, name, cwd, message).await;
    Created { outcome, thread_id: Some(thread_id.to_string()), turn_id }
}

async fn deliver_then_name(
    codex: &dyn CodexApi,
    names: &NameMap,
    naming_wait: Duration,
    thread_id: &str,
    name: &str,
    cwd: &str,
    message: (&str, &str),
) -> (Outcome, Option<String>) {
    let (message_id, frame) = message;
    let started = match codex.expect_turn_started(thread_id).await {
        Ok(waiter) => waiter,
        Err(e) => return (Outcome::failed(e.to_string()), None),
    };
    let turn = json!({"threadId": thread_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    let turn_id = match codex.call("turn/start", turn).await {
        Ok(answer) => answer.pointer("/turn/id").and_then(Value::as_str).map(str::to_string),
        Err(CallError::Lost(reason)) => {
            return (
                Outcome::may_not_have_landed(format!(
                    "turn/start got no answer ({reason}); thread {thread_id} is unnamed and may hold the message"
                )),
                None,
            );
        }
        Err(e) => return (Outcome::failed(e.to_string()), None),
    };
    if !started.wait(naming_wait).await {
        let note = format!("thread {thread_id} is unnamed: no turn/started announcement arrived within {naming_wait:?}");
        return (Outcome::Delivered { note: Some(note) }, turn_id);
    }
    let outcome = match codex.call("thread/name/set", json!({"threadId": thread_id, "name": name})).await {
        Ok(_) => {
            names.insert(name, cwd, thread_id);
            Outcome::codex("started")
        }
        Err(e) => Outcome::Delivered { note: Some(format!("thread {thread_id} is unnamed: thread/name/set failed: {e}")) },
    };
    (outcome, turn_id)
}
