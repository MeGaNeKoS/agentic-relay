use super::*;

#[test]
fn help_after_the_positionals_is_help_not_a_message() {
    let err = parse(&["send", "claude", "sid", "-h"]).err().unwrap();
    assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
}
