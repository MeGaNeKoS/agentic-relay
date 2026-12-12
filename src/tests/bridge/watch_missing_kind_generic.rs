use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;

#[tokio::test]
async fn failure_without_a_kind_gives_the_generic_text_with_the_message() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "boom"}});

    let reply = failure_report(&codex, &turn).await;

    assert_eq!(reply, Some("turn ended: failed: boom".to_string()));
}
