use serde_json::json;

use super::*;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_completion_that_arrives_before_the_wait_is_kept_for_it() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "completed", "error": null});
    codex.finish_turn("u1", turn.clone());

    let completed = codex.expect_turn_completed("u1").await.unwrap();

    assert_eq!(completed.wait().await, Some(turn));
}
