use super::*;

#[test]
fn a_claude_call_with_an_extra_argument_is_refused_with_the_claude_form() {
    let err = parse(&["send", "claude", "a", "b", "c"]).err().unwrap().to_string();
    assert!(err.contains("relay send claude <session id> <message>"), "{err}");
}
