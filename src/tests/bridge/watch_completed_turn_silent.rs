use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;

#[tokio::test]
async fn completed_turn_is_not_reported() {
    let codex = FakeCodex::default();
    let turn = json!({"id": "u1", "status": "completed", "error": null});

    assert_eq!(failure_report(&codex, &turn).await, None);
    assert!(codex.params_of("account/rateLimits/read").is_empty());
}
