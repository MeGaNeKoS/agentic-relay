use std::sync::Arc;

use super::*;
use crate::identity::Identity;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_subscription_closed_before_completion_unsubscribes_and_reports_nothing() {
    let codex = Arc::new(FakeCodex::default());
    codex.on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge_for_claude_caller(&codex);
    let completed = codex.expect_turn_completed("u1").await.unwrap();
    codex.close();

    bridge.finish_watch(&Identity::Codex { thread_id: "lead".into() }, "t1", MESSAGE_ID, "u1", completed).await;

    assert_eq!(codex.methods(), ["thread/unsubscribe"]);
}
