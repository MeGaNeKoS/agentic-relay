use super::*;
use crate::transport::codex::CodexApi;

#[tokio::test]
async fn a_closed_subscription_ends_the_wait_without_a_turn() {
    let codex = FakeCodex::default();
    let completed = codex.expect_turn_completed("u1").await.unwrap();

    codex.close();

    assert_eq!(completed.wait().await, None);
}
