use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::identity::Identity;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_completed_turn_sends_no_report_to_the_sender() {
    let codex = Arc::new(FakeCodex::default());
    codex.on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge_for_claude_caller(&codex);
    let completed = codex.expect_turn_completed("u1").await.unwrap();
    codex.finish_turn("u1", json!({"id": "u1", "status": "completed", "error": null}));

    bridge.finish_watch(&Identity::Codex { thread_id: "lead".into() }, "t1", MESSAGE_ID, "u1", completed).await;

    assert!(codex.params_of("turn/start").is_empty());
    assert_eq!(codex.methods(), ["thread/unsubscribe"]);
}
