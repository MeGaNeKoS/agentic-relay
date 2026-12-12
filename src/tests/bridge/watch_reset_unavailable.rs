use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;

#[tokio::test]
async fn usage_limit_without_a_live_reset_time_reports_the_kind_alone() {
    let codex = FakeCodex::default();
    codex.on("account/rateLimits/read", Err(rejected("rate limits are not available")));
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "limit", "codexErrorInfo": "usageLimitExceeded"}});

    let reply = failure_report(&codex, &turn).await;

    assert_eq!(reply, Some("turn ended: usage limit exceeded".to_string()));
}
