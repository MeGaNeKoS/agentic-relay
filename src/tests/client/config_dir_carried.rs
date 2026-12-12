use super::*;

#[test]
fn a_claude_candidate_carries_the_callers_config_dir() {
    let candidates = collect_candidates(Some("12".into()), Some("sid".into()), "C:/Users/me/.claude-kokage", None, None).unwrap();
    assert_eq!(candidates, vec![Candidate::Claude { pid: 12, session_id: "sid".into(), config_dir: "C:/Users/me/.claude-kokage".into() }]);
}
