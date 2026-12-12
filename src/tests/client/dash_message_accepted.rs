use super::*;

#[test]
fn a_message_starting_with_a_dash_is_accepted_for_every_target() {
    let (_, text) = resolve(&["send", "claude", "sid", "- done"]).unwrap();
    assert_eq!(text, "- done");
    let (_, text) = resolve(&["send", "codex", "tid", "-x"]).unwrap();
    assert_eq!(text, "-x");
    let (_, text) = resolve(&["send", "codex", "worker", "F:/repo", "- done"]).unwrap();
    assert_eq!(text, "- done");
    let (_, text) = resolve(&["send", "agy", "my-task", "- done"]).unwrap();
    assert_eq!(text, "- done");
}
