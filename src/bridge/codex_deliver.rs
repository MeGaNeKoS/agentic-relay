use serde_json::{Value, json};

use crate::outcome::Outcome;
use crate::protocol::DeliveryMode;
use crate::transport::codex::errors::{
    SteerRefusal, active_turn_id, classify_steer, handoff, not_a_handoff,
};
use crate::transport::codex::{CallError, CodexApi};

const EXTERNAL_QUEUE_NOTE: &str =
    "queued (another Codex instance owns the thread and no steerable turn was available)";

pub fn user_input(text: &str) -> Value {
    json!([{"type": "text", "text": text, "text_elements": []}])
}

pub struct Delivery {
    pub outcome: Outcome,
    pub turn_id: Option<String>,
}

impl Delivery {
    fn without_turn(outcome: Outcome) -> Self {
        Self {
            outcome,
            turn_id: None,
        }
    }
}

enum Step {
    Done(Delivery),
    SteerRefused { turn_id: Option<String> },
}

enum Resume {
    Loaded(Value),
    ExternalWriter,
}

enum SteerAttempt {
    Delivered(Delivery),
    Refused(SteerRefusal),
}

fn resume_params(thread_id: &str) -> Value {
    json!({"threadId": thread_id, "excludeTurns": true, "initialTurnsPage": {"limit": 1}})
}

pub async fn deliver(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    deliver_with_mode(codex, thread_id, message_id, frame, DeliveryMode::Default).await
}

pub async fn deliver_with_mode(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
    mode: DeliveryMode,
) -> Delivery {
    match mode {
        DeliveryMode::Default => deliver_default(codex, thread_id, message_id, frame).await,
        DeliveryMode::Steer => steer_only(codex, thread_id, message_id, frame).await,
        DeliveryMode::Queue => queue(codex, thread_id, message_id, frame, "queued").await,
    }
}

async fn deliver_default(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    let first = match resume(codex, thread_id).await {
        Ok(Resume::Loaded(resumed)) => resumed,
        Ok(Resume::ExternalWriter) => {
            return steer_external_writer(codex, thread_id, message_id, frame).await;
        }
        Err(delivery) => return delivery,
    };
    let refused_turn = match act(codex, thread_id, &first, message_id, frame).await {
        Step::Done(delivery) => return delivery,
        Step::SteerRefused { turn_id } => turn_id,
    };

    let second = match resume(codex, thread_id).await {
        Ok(Resume::Loaded(resumed)) => resumed,
        Ok(Resume::ExternalWriter) => {
            return steer_external_writer(codex, thread_id, message_id, frame).await;
        }
        Err(delivery) => return delivery,
    };
    let still_running =
        refused_turn.is_some() && active_turn_id(&second) == refused_turn.as_deref();
    if still_running {
        return queue(codex, thread_id, message_id, frame, "queued").await;
    }
    match act(codex, thread_id, &second, message_id, frame).await {
        Step::Done(delivery) => delivery,
        Step::SteerRefused { .. } => Delivery::without_turn(Outcome::failed("target busy, retry")),
    }
}

async fn resume(codex: &dyn CodexApi, thread_id: &str) -> Result<Resume, Delivery> {
    match codex.call("thread/resume", resume_params(thread_id)).await {
        Ok(resumed) => Ok(Resume::Loaded(resumed)),
        Err(error) if is_external_writer(&error, thread_id) => Ok(Resume::ExternalWriter),
        Err(error) => Err(Delivery::without_turn(not_a_handoff(error))),
    }
}

fn is_external_writer(error: &CallError, thread_id: &str) -> bool {
    matches!(error, CallError::Rejected(rpc) if rpc.code == Some(-32600) && rpc.message == format!("thread {thread_id} already has an active writer"))
}

async fn act(
    codex: &dyn CodexApi,
    thread_id: &str,
    resumed: &Value,
    message_id: &str,
    frame: &str,
) -> Step {
    let status = resumed
        .pointer("/thread/status/type")
        .and_then(Value::as_str);
    match status {
        Some("idle" | "systemError") => {
            Step::Done(start_turn(codex, thread_id, message_id, frame).await)
        }
        Some("active") => match active_turn_id(resumed) {
            Some(turn_id) => steer_default(codex, thread_id, turn_id, message_id, frame).await,
            None => Step::SteerRefused { turn_id: None },
        },
        Some(other) => Step::Done(Delivery::without_turn(Outcome::failed(format!(
            "thread {thread_id} reported the unexpected status {other:?}"
        )))),
        None => Step::Done(Delivery::without_turn(Outcome::failed(format!(
            "thread/resume for {thread_id} reported no status"
        )))),
    }
}

async fn steer_external_writer(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    for attempt in 0..2 {
        let turn_id = match latest_active_turn(codex, thread_id).await {
            Ok(Some(turn_id)) => turn_id,
            Ok(None) => {
                return queue(codex, thread_id, message_id, frame, EXTERNAL_QUEUE_NOTE).await;
            }
            Err(error) if is_thread_not_found(&error, thread_id) => {
                return queue(codex, thread_id, message_id, frame, EXTERNAL_QUEUE_NOTE).await;
            }
            Err(error) => return Delivery::without_turn(not_a_handoff(error)),
        };
        match attempt_steer(codex, thread_id, &turn_id, message_id, frame).await {
            SteerAttempt::Delivered(delivery) => return delivery,
            SteerAttempt::Refused(SteerRefusal::NotSteerable) => {
                return queue(codex, thread_id, message_id, frame, EXTERNAL_QUEUE_NOTE).await;
            }
            SteerAttempt::Refused(SteerRefusal::TurnMoved) if attempt == 0 => {}
            SteerAttempt::Refused(SteerRefusal::TurnMoved) => {
                return Delivery::without_turn(Outcome::failed("target busy, retry"));
            }
        }
    }
    Delivery::without_turn(Outcome::failed("target busy, retry"))
}

async fn latest_active_turn(
    codex: &dyn CodexApi,
    thread_id: &str,
) -> Result<Option<String>, CallError> {
    let page = codex
        .call(
            "thread/turns/list",
            json!({"threadId": thread_id, "limit": 1}),
        )
        .await?;
    let turns = page.get("data").and_then(Value::as_array).ok_or_else(|| {
        CallError::NotSent("thread/turns/list answered without a data array".into())
    })?;
    let Some(turn) = turns.first() else {
        return Ok(None);
    };
    let status = turn.get("status").and_then(Value::as_str).ok_or_else(|| {
        CallError::NotSent("thread/turns/list reported a turn without a status".into())
    })?;
    match status {
        "inProgress" => {}
        "completed" | "interrupted" | "failed" => return Ok(None),
        other => {
            return Err(CallError::NotSent(format!(
                "thread/turns/list reported an unexpected turn status {other:?}"
            )));
        }
    }
    turn.get("id")
        .and_then(Value::as_str)
        .filter(|turn_id| !turn_id.is_empty())
        .map(|turn_id| Some(turn_id.to_string()))
        .ok_or_else(|| {
            CallError::NotSent("thread/turns/list reported an active turn without an id".into())
        })
}

fn is_thread_not_found(error: &CallError, thread_id: &str) -> bool {
    matches!(error, CallError::Rejected(rpc) if rpc.code == Some(-32600) && rpc.message == format!("thread not found: {thread_id}"))
}

async fn steer_only(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    let mut resumed = match resume(codex, thread_id).await {
        Ok(Resume::Loaded(resumed)) => resumed,
        Ok(Resume::ExternalWriter) => {
            return steer_external_only(codex, thread_id, message_id, frame).await;
        }
        Err(delivery) => return delivery,
    };
    for attempt in 0..2 {
        let Some(turn_id) = resumed_active_turn_id(&resumed) else {
            return Delivery::without_turn(Outcome::failed(
                "explicit steering requires an active Codex turn",
            ));
        };
        match attempt_steer(codex, thread_id, turn_id, message_id, frame).await {
            SteerAttempt::Delivered(delivery) => return delivery,
            SteerAttempt::Refused(SteerRefusal::NotSteerable) => {
                return Delivery::without_turn(Outcome::failed(
                    "the active Codex turn does not accept steering",
                ));
            }
            SteerAttempt::Refused(SteerRefusal::TurnMoved) if attempt == 0 => {
                match resume(codex, thread_id).await {
                    Ok(Resume::Loaded(latest)) => resumed = latest,
                    Ok(Resume::ExternalWriter) => {
                        return steer_external_only(codex, thread_id, message_id, frame).await;
                    }
                    Err(delivery) => return delivery,
                }
            }
            SteerAttempt::Refused(SteerRefusal::TurnMoved) => {
                return Delivery::without_turn(Outcome::failed("target busy, retry"));
            }
        }
    }
    Delivery::without_turn(Outcome::failed("target busy, retry"))
}

fn resumed_active_turn_id(resumed: &Value) -> Option<&str> {
    if resumed
        .pointer("/thread/status/type")
        .and_then(Value::as_str)
        != Some("active")
    {
        return None;
    }
    active_turn_id(resumed)
}

async fn steer_external_only(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    for attempt in 0..2 {
        let turn_id = match latest_active_turn(codex, thread_id).await {
            Ok(Some(turn_id)) => turn_id,
            Ok(None) => {
                return Delivery::without_turn(Outcome::failed(
                    "explicit steering requires an active Codex turn",
                ));
            }
            Err(error) => return Delivery::without_turn(not_a_handoff(error)),
        };
        match attempt_steer(codex, thread_id, &turn_id, message_id, frame).await {
            SteerAttempt::Delivered(delivery) => return delivery,
            SteerAttempt::Refused(SteerRefusal::NotSteerable) => {
                return Delivery::without_turn(Outcome::failed(
                    "the active Codex turn does not accept steering",
                ));
            }
            SteerAttempt::Refused(SteerRefusal::TurnMoved) if attempt == 0 => {}
            SteerAttempt::Refused(SteerRefusal::TurnMoved) => {
                return Delivery::without_turn(Outcome::failed("target busy, retry"));
            }
        }
    }
    Delivery::without_turn(Outcome::failed("target busy, retry"))
}

async fn attempt_steer(
    codex: &dyn CodexApi,
    thread_id: &str,
    turn_id: &str,
    message_id: &str,
    frame: &str,
) -> SteerAttempt {
    let params = json!({"threadId": thread_id, "expectedTurnId": turn_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    match codex.call("turn/steer", params).await {
        Err(CallError::Rejected(error)) => match classify_steer(&error) {
            Some(refusal) => SteerAttempt::Refused(refusal),
            None => {
                SteerAttempt::Delivered(Delivery::without_turn(Outcome::failed(error.to_string())))
            }
        },
        result => SteerAttempt::Delivered(delivered_or(result, "/turnId", "steered")),
    }
}

async fn steer_default(
    codex: &dyn CodexApi,
    thread_id: &str,
    turn_id: &str,
    message_id: &str,
    frame: &str,
) -> Step {
    match attempt_steer(codex, thread_id, turn_id, message_id, frame).await {
        SteerAttempt::Delivered(delivery) => Step::Done(delivery),
        SteerAttempt::Refused(SteerRefusal::NotSteerable) => {
            Step::Done(queue(codex, thread_id, message_id, frame, "queued").await)
        }
        SteerAttempt::Refused(SteerRefusal::TurnMoved) => Step::SteerRefused {
            turn_id: Some(turn_id.to_string()),
        },
    }
}

fn delivered_or(result: Result<Value, CallError>, turn_pointer: &str, mode: &str) -> Delivery {
    match handoff(result) {
        Ok(answer) => Delivery {
            outcome: Outcome::codex(mode),
            turn_id: answer
                .pointer(turn_pointer)
                .and_then(Value::as_str)
                .map(str::to_string),
        },
        Err(outcome) => Delivery::without_turn(outcome),
    }
}

async fn start_turn(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
) -> Delivery {
    let params = json!({"threadId": thread_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    delivered_or(
        codex.call("turn/start", params).await,
        "/turn/id",
        "started",
    )
}

async fn queue(
    codex: &dyn CodexApi,
    thread_id: &str,
    message_id: &str,
    frame: &str,
    receipt: &str,
) -> Delivery {
    let params = json!({"threadId": thread_id, "clientUserMessageId": message_id, "input": user_input(frame)});
    match handoff(codex.call("thread/queue/add", params).await) {
        Ok(_) => Delivery::without_turn(Outcome::codex(receipt)),
        Err(outcome) => Delivery::without_turn(outcome),
    }
}
