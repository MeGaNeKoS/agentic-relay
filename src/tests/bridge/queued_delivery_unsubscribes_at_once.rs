use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

#[tokio::test]
async fn a_queued_delivery_has_no_turn_to_watch_so_the_thread_unsubscribes_at_once() {
    let codex = Arc::new(FakeCodex::default());
    codex
        .on("thread/resume", Ok(active("turn-9")))
        .on("turn/steer", Err(not_steerable()))
        .on("thread/queue/add", Ok(json!({"queuedSubmission": {"id": "q1"}})))
        .on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge_for_claude_caller(&codex);

    let outcome = bridge.send(1, MESSAGE_ID, &claude_caller(), &Target::CodexId { thread_id: "t1".into() }, "hi").await;

    assert_eq!(outcome, Outcome::codex("queued"));
    assert_eq!(codex.methods().last().map(String::as_str), Some("thread/unsubscribe"));
}
