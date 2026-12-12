use super::*;
use crate::transport::agy::stop_hook::{StopHookInput, reply_body};
use std::path::PathBuf;

fn input(termination_reason: &str) -> StopHookInput {
    StopHookInput {
        conversation_id: CONVERSATION_ID.to_string(),
        transcript_path: PathBuf::new(),
        termination_reason: termination_reason.to_string(),
        error: None,
    }
}

#[test]
fn model_stop_replies_with_the_latest_model_response_of_the_turn() {
    let first = record(4, "MODEL", "PLANNER_RESPONSE", "first");
    let last = record(6, "MODEL", "PLANNER_RESPONSE", "the answer");
    let turn = [&first, &last];

    assert_eq!(reply_body(&turn, &input("model_stop")), "the answer");
}

#[test]
fn other_termination_reasons_reply_with_the_reason() {
    let turn: [&_; 0] = [];

    assert_eq!(reply_body(&turn, &input("max_steps_exceeded")), "turn ended: max_steps_exceeded");
}
