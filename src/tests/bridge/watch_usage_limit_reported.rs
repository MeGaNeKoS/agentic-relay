use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;
use crate::bridge::local_clock::local_hhmm;

const RESET_EPOCH: i64 = 1_800_000_000;

#[tokio::test]
async fn usage_limit_failure_is_reported_with_its_kind_and_reset_time() {
    let codex = FakeCodex::default();
    codex.on("account/rateLimits/read", Ok(json!({"rateLimits": {"primary": {"usedPercent": 100, "resetsAt": RESET_EPOCH}}})));
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "limit", "codexErrorInfo": "usageLimitExceeded"}});

    let reply = failure_report(&codex, &turn).await;

    assert_eq!(reply, Some(format!("turn ended: usage limit exceeded, resets {}", local_hhmm(RESET_EPOCH).unwrap())));
}
