use super::*;

#[test]
fn a_non_claude_target_does_not_carry_a_config_dir() {
    let (a, _) = resolve_in(&["send", "codex", "tid", "hello"], "C:/a").unwrap();
    let (b, _) = resolve_in(&["send", "codex", "tid", "hello"], "C:/b").unwrap();
    assert_eq!(a, b);
}
