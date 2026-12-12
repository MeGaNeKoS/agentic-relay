use super::*;
use crate::transport::agy::stream::mentions_message;

#[test]
fn mentions_message_finds_the_frame_in_a_user_input_step() {
    let update = serde_json::json!({
        "update": {"mainTrajectoryUpdate": {"stepsUpdate": {
            "indices": [2],
            "steps": [{
                "type": "CORTEX_STEP_TYPE_USER_INPUT",
                "userInput": {"items": [{"text": FRAME}]}
            }]
        }}}
    });

    assert!(mentions_message(&update, MESSAGE_ID));
}
