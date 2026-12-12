use super::*;

#[test]
fn codex_id_form_takes_a_thread_id_and_a_message() {
    let (target, text) = resolve(&["send", "codex", "tid", "hello"]).unwrap();
    assert_eq!(target, Target::CodexId { thread_id: "tid".into() });
    assert_eq!(text, "hello");
}
