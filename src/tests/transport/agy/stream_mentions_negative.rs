use super::*;
use crate::transport::agy::stream::mentions_message;

#[test]
fn mentions_message_ignores_model_steps_that_quote_the_frame() {
    let update = serde_json::json!({
        "update": {"mainTrajectoryUpdate": {"stepsUpdate": {
            "indices": [3],
            "steps": [{
                "type": "CORTEX_STEP_TYPE_PLANNER_RESPONSE",
                "plannerResponse": {"response": FRAME}
            }]
        }}}
    });

    assert!(!mentions_message(&update, MESSAGE_ID));
}
