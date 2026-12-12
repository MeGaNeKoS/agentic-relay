use super::*;
use crate::outcome::Outcome;
use crate::transport::agy::deliver::deliver_with;
use tokio::net::TcpListener;

#[tokio::test]
async fn delivery_may_not_have_landed_when_the_state_stream_closes_before_the_step() {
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
        let _ = read_request(&mut post).await;
        respond(&mut post, "200 OK", "{}").await;
        drop(stream);
    });

    let outcome = deliver_with(dir.path(), CONVERSATION_ID, FRAME, "test-secret", move |pid| {
        Ok((pid == 9999).then_some(start_time))
    })
    .await;

    match outcome {
        Outcome::MayNotHaveLanded(reason) => {
            assert!(reason.contains("closed the state stream"), "{reason}");
        }
        other => panic!("expected may not have landed, got {other:?}"),
    }
    server.await.unwrap();
}
