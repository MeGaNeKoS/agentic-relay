use serde_json::json;

use super::*;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_waiting_turn_ends_when_its_completion_arrives() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "busy", "codexErrorInfo": "serverOverloaded"}});
    let completed = codex.expect_turn_completed("u1").await.unwrap();
    let waiting = tokio::spawn(completed.wait());

    codex.finish_turn("u1", turn.clone());

    assert_eq!(waiting.await.unwrap(), Some(turn));
}
