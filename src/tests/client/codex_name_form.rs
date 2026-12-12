use super::*;

#[test]
fn codex_name_form_takes_a_name_a_cwd_and_a_message() {
    let (target, text) = resolve(&["send", "codex", "worker", "F:/repo", "hello"]).unwrap();
    assert_eq!(target, Target::CodexName { name: "worker".into(), cwd: "F:/repo".into() });
    assert_eq!(text, "hello");
}
