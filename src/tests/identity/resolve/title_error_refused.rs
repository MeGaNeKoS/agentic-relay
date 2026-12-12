use super::*;
use crate::identity::resolve_caller;

#[tokio::test]
async fn an_agy_conversation_whose_title_cannot_be_read_is_refused() {
    let env = FakeEnvironment { chain: vec![ancestor(1, 10), ancestor(70, 700)], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: Some(Err(anyhow::anyhow!("database disk image is malformed"))) };
    let refusal = resolve_caller(&[agy("c1")], 1, &env, &NoCalls).await.unwrap_err();
    assert!(refusal.0.contains("database disk image is malformed"), "{}", refusal.0);
}
