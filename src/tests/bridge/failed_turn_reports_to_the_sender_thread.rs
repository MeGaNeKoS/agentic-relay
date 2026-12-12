use std::sync::Arc;

use super::*;
use crate::identity::Identity;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_failed_turn_is_reported_to_the_sender_thread() {
    let codex = Arc::new(FakeCodex::default());
    codex
        .on("thread/unsubscribe", Ok(json!({})))
        .on("thread/resume", Ok(idle()))
        .on("turn/start", Ok(json!({"turn": {"id": "r1"}})))
        .on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge_for_claude_caller(&codex);
    use crate::routes::Endpoint;
    let lead = Endpoint::new(Identity::Codex { thread_id: "lead".into() }, None);
    let worker = Endpoint::new(Identity::Codex { thread_id: "t1".into() }, None);
    bridge.routes.record(MESSAGE_ID, &lead, &worker).unwrap();
    let completed = codex.expect_turn_completed("u1").await.unwrap();
    codex.finish_turn("u1", json!({"id": "u1", "status": "failed", "error": {"message": "busy", "codexErrorInfo": "serverOverloaded"}}));

    bridge.finish_watch(&Identity::Codex { thread_id: "lead".into() }, "t1", MESSAGE_ID, "u1", completed).await;

    let report = &codex.params_of("turn/start")[0];
    assert_eq!(report["threadId"], "lead");
    let text = report["input"][0]["text"].as_str().unwrap();
    assert!(text.contains(&format!("in-reply-to=\"{MESSAGE_ID}\"")), "{text}");
    assert!(text.contains("turn ended: server overloaded"), "{text}");
}
