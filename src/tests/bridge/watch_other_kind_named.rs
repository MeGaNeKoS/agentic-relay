use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;

#[tokio::test]
async fn other_failure_kind_is_named_in_words_without_a_reset_time() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "busy", "codexErrorInfo": "serverOverloaded"}});

    let reply = failure_report(&codex, &turn).await;

    assert_eq!(reply, Some("turn ended: server overloaded".to_string()));
    assert!(codex.params_of("account/rateLimits/read").is_empty());
}
