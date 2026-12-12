use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;
use crate::transport::agy::rpc::NOT_STARTED_THROUGH_RELAY;
use tokio::net::TcpListener;

#[tokio::test]
async fn delivery_fails_without_sending_when_the_send_is_rejected_with_401() {
    let dir = tempfile::tempdir().unwrap();
    create_mock_agy_env(dir.path(), CONVERSATION_ID, "Title");
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let start_time = write_cli_log(&dir.path().join("log"), "cli-test.log", 9999, port, Some(CONVERSATION_ID));

    let server = tokio::spawn(async move {
        serve_model(&listener).await;
        let (mut stream, _) = listener.accept().await.unwrap();
        let _ = read_request(&mut stream).await;
        open_state_stream(&mut stream).await;

        let (mut post, _) = listener.accept().await.unwrap();
        let (head, _) = read_request(&mut post).await;
        assert!(head.contains("SendUserCascadeMessage"));
        respond(&mut post, "401 Unauthorized", "Unauthorized").await;
    });

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "wrong-secret", move |pid| {
        Ok((pid == 9999).then_some(start_time))
    })
    .await;

    assert_eq!(outcome, Outcome::failed(NOT_STARTED_THROUGH_RELAY));
    server.await.unwrap();
}
