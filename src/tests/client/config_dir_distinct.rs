use super::*;

#[test]
fn two_callers_in_different_config_dirs_get_different_candidates() {
    let a = collect_candidates(Some("12".into()), Some("sid".into()), "C:/Users/me/.claude", None, None).unwrap();
    let b = collect_candidates(Some("12".into()), Some("sid".into()), "C:/Users/me/.claude-kokage", None, None).unwrap();
    assert_ne!(a, b);
}
