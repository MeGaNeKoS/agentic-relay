use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

#[tokio::test]
async fn a_delivered_turn_keeps_its_thread_subscribed_until_it_completes() {
    let codex = Arc::new(FakeCodex::default());
    codex.on("thread/resume", Ok(idle())).on("turn/start", Ok(json!({"turn": {"id": "u1"}})));
    let bridge = bridge_for_claude_caller(&codex);

    let outcome = bridge.send(1, MESSAGE_ID, &claude_caller(), &Target::CodexId { thread_id: "t1".into() }, "hi").await;

    assert_eq!(outcome, Outcome::codex("started"));
    assert_eq!(codex.methods(), ["thread/resume", "turn/start"]);
}
