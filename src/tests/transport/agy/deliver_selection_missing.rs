use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;

#[tokio::test]
async fn delivery_fails_before_connecting_when_the_log_names_no_selected_model() {
    let dir = tempfile::tempdir().unwrap();
    create_mock_agy_env(dir.path(), CONVERSATION_ID, "Title");
    let start_time = write_cli_log_selecting(
        &dir.path().join("log"),
        "cli-test.log",
        9999,
        1,
        Some(CONVERSATION_ID),
        &[],
    );

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "test-secret", move |pid| {
        Ok((pid == 9999).then_some(start_time))
    })
    .await;

    match outcome {
        Outcome::Failed(reason) => assert!(reason.contains("no selected model"), "{reason}"),
        other => panic!("expected failure, got {other:?}"),
    }
}
