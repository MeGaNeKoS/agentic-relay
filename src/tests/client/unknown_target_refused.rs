use super::*;

#[test]
fn an_unknown_target_is_refused_with_every_form() {
    let err = parse(&["send", "gemini", "x", "hello"]).err().unwrap().to_string();
    assert!(err.contains("relay send claude <session id> <message>"), "{err}");
    assert!(err.contains("relay send agy <conversation id or title> <message>"), "{err}");
}
