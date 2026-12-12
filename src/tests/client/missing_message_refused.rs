use super::*;

#[test]
fn a_codex_call_without_a_message_is_refused_with_both_codex_forms() {
    let err = parse(&["send", "codex", "hello"]).err().unwrap().to_string();
    assert!(err.contains("relay send codex <thread id> <message>"), "{err}");
    assert!(err.contains("relay send codex <name> <cwd> <message>"), "{err}");
}
