use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;

#[tokio::test]
async fn delivery_fails_before_connecting_when_no_live_process_owns_the_conversation() {
    let dir = tempfile::tempdir().unwrap();
    create_mock_agy_env(dir.path(), CONVERSATION_ID, "Title");

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "test-secret", |_pid| Ok(None)).await;

    match outcome {
        Outcome::Failed(reason) => {
            assert!(reason.contains("no live agy process found"), "{reason}");
        }
        other => panic!("expected failure, got {other:?}"),
    }
}
