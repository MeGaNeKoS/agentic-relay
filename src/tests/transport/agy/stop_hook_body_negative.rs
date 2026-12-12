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
