use serde_json::{Value, json};

use crate::outcome::Outcome;
use crate::transport::codex::errors::{SteerRefusal, active_turn_id, classify_steer, handoff, not_a_handoff};
use crate::transport::codex::{CallError, CodexApi};

pub fn user_input(text: &str) -> Value {
    json!([{"type": "text", "text": text, "text_elements": []}])
}

pub struct Delivery {
    pub outcome: Outcome,
    pub turn_id: Option<String>,
}

impl Delivery {
    fn without_turn(outcome: Outcome) -> Self {
        Self { outcome, turn_id: None }
    }
}

enum Step {
    Done(Delivery),
    SteerRefused { turn_id: Option<String> },
}

fn resume_params(thread_id: &str) -> Value {
    json!({"threadId": thread_id, "excludeTurns": true, "initialTurnsPage": {"limit": 1}})
}

pub async fn deliver(codex: &dyn CodexApi, thread_id: &str, message_id: &str, frame: &str) -> Delivery {
    let first = match resume_or_queue(codex, thread_id, message_id, frame).await {
        Ok(resumed) => resumed,
        Err(delivery) => return delivery,
    };
    let refused_turn = match act(codex, thread_id, &first, message_id, frame).await {
        Step::Done(delivery) => return delivery,
        Step::SteerRefused { turn_id } => turn_id,
    };

    let second = match resume_or_queue(codex, thread_id, message_id, frame).await {
        Ok(resumed) => resumed,
        Err(delivery) => return delivery,
    };
    let still_running = refused_turn.is_some() && active_turn_id(&second) == refused_turn.as_deref();
    if still_running {
        return queue(codex, thread_id, message_id, frame).await;
    }
    match act(codex, thread_id, &second, message_id, frame).await {
        Step::Done(delivery) => delivery,
        Step::SteerRefused { .. } => Delivery::without_turn(Outcome::failed("target busy, retry")),
    }
}

async fn resume_or_queue(codex: &dyn CodexApi, thread_id: &str, message_id: &str, frame: &str) -> Result<Value, Delivery> {
    match codex.call("thread/resume", resume_params(thread_id)).await {
        Ok(resumed) => Ok(resumed),
        Err(CallError::Rejected(error)) if error.code == Some(-32600) && error.message == format!("thread {thread_id} already has an active writer") => {
            Err(queue(codex, thread_id, message_id, frame).await)
        }
        Err(error) => Err(Delivery::without_turn(not_a_handoff(error))),
    }
}

async fn act(codex: &dyn CodexApi, thread_id: &str, resumed: &Value, message_id: &str, frame: &str) -> Step {
    let status = resumed.pointer("/thread/status/type").and_then(Value::as_str);
    match status {
        Some("idle" | "systemError") => Step::Done(start_turn(codex, thread_id, message_id, frame).await),
        Some("active") => match active_turn_id(resumed) {
            Some(turn_id) => steer(codex, thread_id, turn_id, message_id, frame).await,
            None => Step::SteerRefused { turn_id: None },
        },
        Some(other) => Step::Done(Delivery::without_turn(Outcome::failed(format!("thread {thread_id} reported the unexpected status {other:?}")))),
        None => Step::Done(Delivery::without_turn(Outcome::failed(format!("thread/resume for {thread_id} reported no status")))),
    }
}

fn delivered_or(result: Result<Value, CallError>, turn_pointer: &str, mode: &str) -> Delivery {
    match handoff(result) {
        Ok(answer) => Delivery {
            outcome: Outcome::codex(mode),
            turn_id: answer.pointer(turn_pointer).and_then(Value::as_str).map(str::to_string),
        },
        Err(outcome) => Delivery::without_turn(outcome),
    }
}

async fn start_turn(codex: &dyn CodexApi, thread_id: &str, message_id: &str, frame: &str) -> Delivery {
    let params = json!({"threadId": thread_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    delivered_or(codex.call("turn/start", params).await, "/turn/id", "started")
}

async fn steer(codex: &dyn CodexApi, thread_id: &str, turn_id: &str, message_id: &str, frame: &str) -> Step {
    let params = json!({"threadId": thread_id, "expectedTurnId": turn_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    match codex.call("turn/steer", params).await {
        Err(CallError::Rejected(e)) => match classify_steer(&e) {
            Some(SteerRefusal::NotSteerable) => Step::Done(queue(codex, thread_id, message_id, frame).await),
            Some(SteerRefusal::TurnMoved) => Step::SteerRefused { turn_id: Some(turn_id.to_string()) },
            None => Step::Done(Delivery::without_turn(Outcome::failed(e.to_string()))),
        },
        other => Step::Done(delivered_or(other, "/turnId", "steered")),
    }
}

async fn queue(codex: &dyn CodexApi, thread_id: &str, message_id: &str, frame: &str) -> Delivery {
    let params = json!({"threadId": thread_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    match handoff(codex.call("thread/queue/add", params).await) {
        Ok(_) => Delivery::without_turn(Outcome::codex("queued")),
        Err(outcome) => Delivery::without_turn(outcome),
    }
}
