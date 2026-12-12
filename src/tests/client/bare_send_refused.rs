use super::*;

#[test]
fn a_bare_send_is_refused_with_every_form() {
    let err = parse(&["send"]).err().unwrap().to_string();
    assert!(err.contains("relay send claude <session id> <message>"), "{err}");
    assert!(err.contains("relay send codex <thread id> <message>"), "{err}");
    assert!(err.contains("relay send codex <name> <cwd> <message>"), "{err}");
    assert!(err.contains("relay send agy <conversation id or title> <message>"), "{err}");
}
