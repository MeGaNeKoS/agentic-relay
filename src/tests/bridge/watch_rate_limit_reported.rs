use serde_json::json;

use super::super::codex_watch::failure_report;
use super::*;
use crate::bridge::local_clock::local_hhmm;

const SECONDARY_RESET_EPOCH: i64 = 1_800_003_600;

#[tokio::test]
async fn rate_limit_failure_is_reported_with_the_window_that_ran_out() {
    let codex = FakeCodex::default();
    codex.on(
        "account/rateLimits/read",
        Ok(json!({"rateLimits": {
            "primary": {"usedPercent": 35, "resetsAt": 1800000000},
            "secondary": {"usedPercent": 100, "resetsAt": SECONDARY_RESET_EPOCH}
        }})),
    );
    let turn = json!({"id": "u1", "status": "failed", "error": {"message": "slow down", "codexErrorInfo": "rateLimitExceeded"}});

    let reply = failure_report(&codex, &turn).await;

    assert_eq!(reply, Some(format!("turn ended: rate limit exceeded, resets {}", local_hhmm(SECONDARY_RESET_EPOCH).unwrap())));
}
