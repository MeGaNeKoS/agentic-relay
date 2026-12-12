use super::*;
use crate::identity::resolve_caller;

#[tokio::test]
async fn an_agy_conversation_without_a_name_has_none() {
    let env = FakeEnvironment { chain: vec![ancestor(1, 10), ancestor(70, 700)], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: Some(Ok(None)) };
    let caller = resolve_caller(&[agy("c1")], 1, &env, &NoCalls).await.unwrap();
    assert_eq!(caller.name, None);
}

#[tokio::test]
async fn an_agy_name_that_cleans_to_empty_is_none() {
    let env = FakeEnvironment { chain: vec![ancestor(1, 10), ancestor(70, 700)], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: Some(Ok(Some("\"<>\"\u{2028}".into()))) };
    let caller = resolve_caller(&[agy("c1")], 1, &env, &NoCalls).await.unwrap();
    assert_eq!(caller.name, None);
}
