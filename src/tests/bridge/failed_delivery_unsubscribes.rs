use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

#[tokio::test]
async fn a_failed_delivery_unsubscribes_the_thread() {
    let codex = Arc::new(FakeCodex::default());
    codex.on("thread/resume", Err(rejected("thread is archived"))).on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge_for_claude_caller(&codex);

    let outcome = bridge.send(1, MESSAGE_ID, &claude_caller(), &Target::CodexId { thread_id: "t1".into() }, "hi").await;

    assert!(matches!(outcome, Outcome::Failed(_)));
    assert_eq!(codex.methods().last().map(String::as_str), Some("thread/unsubscribe"));
}
