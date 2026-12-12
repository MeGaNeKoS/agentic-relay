use super::*;

#[test]
fn help_is_a_success_exit() {
    assert_eq!(failure_code(&["send", "claude", "-h"]), ExitCode::SUCCESS);
}
