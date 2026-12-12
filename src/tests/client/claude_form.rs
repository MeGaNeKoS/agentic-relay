use super::*;

#[test]
fn claude_form_takes_a_session_id_and_a_message() {
    let (target, text) = resolve(&["send", "claude", "sid", "hello"]).unwrap();
    assert_eq!(target, Target::Claude { session_id: "sid".into(), config_dir: CONFIG_DIR.into() });
    assert_eq!(text, "hello");
}
