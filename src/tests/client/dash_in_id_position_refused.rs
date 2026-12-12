use super::*;

#[test]
fn a_dash_in_the_session_id_position_is_refused_as_a_flag() {
    let err = parse(&["send", "claude", "-x", "hello"]).err().unwrap().to_string();
    assert!(err.contains("unexpected argument '-x'"), "{err}");
}
