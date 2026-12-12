use super::*;

#[test]
fn an_unknown_target_is_a_usage_error_that_exits_one() {
    assert_eq!(failure_code(&["send", "gemini", "x", "hello"]), ExitCode::from(1));
}
