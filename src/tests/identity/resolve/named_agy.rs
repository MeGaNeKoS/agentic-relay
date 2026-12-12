use super::*;
use crate::identity::{Caller, Identity, resolve_caller};

#[tokio::test]
async fn a_named_agy_conversation_carries_its_name() {
    let env = FakeEnvironment { chain: vec![ancestor(1, 10), ancestor(70, 700)], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: Some(Ok(Some("refactor plan".into()))) };
    let caller = resolve_caller(&[agy("c1")], 1, &env, &NoCalls).await.unwrap();
    assert_eq!(caller, Caller { identity: Identity::Agy { conversation_id: "c1".into() }, name: Some("refactor plan".into()), mode: None });
}
