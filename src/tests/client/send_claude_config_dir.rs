use super::*;

#[test]
fn a_claude_send_target_carries_the_callers_config_dir() {
    let (target, _) = resolve_in(&["send", "claude", "sid", "hello"], "C:/Users/me/.claude-kokage").unwrap();
    assert_eq!(target, Target::Claude { session_id: "sid".into(), config_dir: "C:/Users/me/.claude-kokage".into() });
}
