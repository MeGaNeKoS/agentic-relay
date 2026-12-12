use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;
use tokio::net::TcpListener;

#[tokio::test]
async fn delivery_fails_before_sending_when_the_selected_label_is_not_listed() {
    let dir = tempfile::tempdir().unwrap();
    create_mock_agy_env(dir.path(), CONVERSATION_ID, "Title");
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let start_time = write_cli_log_selecting(
        &dir.path().join("log"),
        "cli-test.log",
        9999,
        port,
        Some(CONVERSATION_ID),
        &["Gemini 3.8 Flash (Low)"],
    );

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let (head, _) = read_request(&mut socket).await;
        assert!(head.contains("GetCascadeModelConfigData"), "{head}");
        respond(&mut socket, "200 OK", MODEL_RESPONSE).await;
    });

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "test-secret", move |pid| {
        Ok((pid == 9999).then_some(start_time))
    })
    .await;

    match outcome {
        Outcome::Failed(reason) => assert!(reason.contains("Gemini 3.8 Flash (Low)"), "{reason}"),
        other => panic!("expected failure, got {other:?}"),
    }
    server.await.unwrap();
}
