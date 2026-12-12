use serde_json::json;

use super::*;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_completion_for_another_turn_does_not_end_the_wait() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "completed", "error": null});
    let completed = codex.expect_turn_completed("u1").await.unwrap();
    let waiting = tokio::spawn(completed.wait());

    codex.finish_turn("u2", json!({"id": "u2", "status": "failed", "error": null}));
    codex.finish_turn("u1", turn.clone());

    assert_eq!(waiting.await.unwrap(), Some(turn));
}
