use super::*;
use crate::transport::agy::stop_hook::{StopHookInput, reply_body};
use std::path::PathBuf;

#[test]
fn no_tool_call_is_a_normal_end_and_replies_with_the_latest_model_response() {
    let first = record(4, "MODEL", "PLANNER_RESPONSE", "first");
    let last = record(6, "MODEL", "PLANNER_RESPONSE", "the answer");
    let turn = [&first, &last];
    let input = StopHookInput {
        conversation_id: CONVERSATION_ID.to_string(),
        transcript_path: PathBuf::new(),
        termination_reason: "NO_TOOL_CALL".to_string(),
        error: None,
    };

    assert_eq!(reply_body(&turn, &input), "the answer");
}
