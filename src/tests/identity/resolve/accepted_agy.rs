use super::*;
use crate::identity::resolve::select_candidate;

#[test]
fn agy_candidate_is_kept_when_its_process_is_an_ancestor() {
    let env = FakeEnvironment { chain: vec![], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: None };
    let chain = [ancestor(10, 100), ancestor(70, 700)];
    assert_eq!(select_candidate(&[agy("c1")], &chain, &env).unwrap().candidate, agy("c1"));
}
