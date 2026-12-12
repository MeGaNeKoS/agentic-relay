use super::*;
use crate::identity::resolve::select_candidate;

fn refusal(candidates: &[Candidate], chain: &[Ancestor], env: &FakeEnvironment) -> String {
    select_candidate(candidates, chain, env).unwrap_err().0
}

#[test]
fn agy_candidate_whose_process_is_not_an_ancestor_is_refused() {
    let env = FakeEnvironment { chain: vec![], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: None };
    let reason = refusal(&[agy("c1")], &[ancestor(10, 100)], &env);
    assert!(reason.contains("not an ancestor"), "{reason}");
}

#[test]
fn agy_candidate_without_a_live_process_is_refused() {
    let env = FakeEnvironment { chain: vec![], sessions: vec![], daemon: None, agy_proc: None, agy_title: None };
    let reason = refusal(&[agy("c1")], &[ancestor(10, 100)], &env);
    assert!(reason.contains("no live agy process"), "{reason}");
}

#[test]
fn agy_process_reused_pid_with_a_different_start_time_is_refused() {
    let env = FakeEnvironment { chain: vec![], sessions: vec![], daemon: None, agy_proc: Some(ancestor(70, 700)), agy_title: None };
    let reason = refusal(&[agy("c1")], &[ancestor(10, 100), ancestor(70, 701)], &env);
    assert!(reason.contains("not an ancestor"), "{reason}");
}
