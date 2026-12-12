use super::*;

#[test]
fn a_missing_message_is_a_usage_error_that_exits_one() {
    assert_eq!(failure_code(&["send", "claude", "sid"]), ExitCode::from(1));
}
