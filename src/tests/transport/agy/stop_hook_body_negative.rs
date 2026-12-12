use super::*;
use crate::transport::agy::stop_hook::{StopHookInput, reply_body};
use std::path::PathBuf;

#[test]
fn model_stop_without_a_model_response_says_so() {
    let input = StopHookInput {
        conversation_id: CONVERSATION_ID.to_string(),
        transcript_path: PathBuf::new(),
        termination_reason: "model_stop".to_string(),
        error: None,
    };
    let turn: [&_; 0] = [];

    assert_eq!(
        reply_body(&turn, &input),
        "turn ended: model_stop, but no model response was recorded"
    );
}

#[test]
fn a_combined_answer_is_never_forwarded_to_the_senders() {
    let input = StopHookInput {
        conversation_id: CONVERSATION_ID.to_string(),
        transcript_path: PathBuf::new(),
        termination_reason: "model_stop".into(),
        error: None,
    };
    let first = record(0, "USER_EXPLICIT", "USER_INPUT", FRAME);
    let second = record(1, "USER_EXPLICIT", "USER_INPUT", "another request");
    let answer = record(2, "MODEL", "PLANNER_RESPONSE", "combined answer");
    let combined = record(0, "USER_EXPLICIT", "USER_INPUT", &format!("{FRAME}\n{FRAME}"));
    for turn in [vec![&first, &second, &answer], vec![&combined, &answer]] {
        assert_eq!(reply_body(&turn, &input), "turn ended: multiple inputs shared this turn, automatic answer withheld");
    }
}
