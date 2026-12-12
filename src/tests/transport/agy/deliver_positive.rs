use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;
use tokio::net::TcpListener;

#[tokio::test]
async fn delivery_is_confirmed_by_the_user_input_step_on_the_state_stream() {
    let dir = tempfile::tempdir().unwrap();
    create_mock_agy_env(dir.path(), CONVERSATION_ID, "Title");
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let start_time = write_cli_log(&dir.path().join("log"), "cli-test.log", 9999, port, Some(CONVERSATION_ID));

    let server = tokio::spawn(async move {
        serve_model(&listener).await;
        let (mut stream, _) = listener.accept().await.unwrap();
        let (head, _) = read_request(&mut stream).await;
        assert!(head.contains("StreamAgentStateUpdates"));
        assert!(head.contains("x-codeium-csrf-token: test-secret"));
        open_state_stream(&mut stream).await;

        let (mut post, _) = listener.accept().await.unwrap();
        let (head, body) = read_request(&mut post).await;
        assert!(head.contains("SendUserCascadeMessage"));
        assert!(body.contains("\"model\":\"MODEL_TEST\""), "{body}");
        respond(&mut post, "200 OK", "{}").await;

        stream.write_all(&user_input_envelope(FRAME)).await.unwrap();
        stream.flush().await.unwrap();
    });

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "test-secret", move |pid| {
        Ok((pid == 9999).then_some(start_time))
    })
    .await;

    assert_eq!(outcome, Outcome::delivered());
    server.await.unwrap();
}
