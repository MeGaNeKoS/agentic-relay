use super::*;

#[test]
fn send_help_prints_every_form() {
    let err = parse(&["send", "-h"]).err().unwrap();
    assert_eq!(err.kind(), clap::error::ErrorKind::DisplayHelp);
    let help = err.to_string();
    assert!(help.contains("relay send claude <session id> <message>"), "{help}");
    assert!(help.contains("relay send codex <thread id> <message>"), "{help}");
    assert!(help.contains("relay send codex <name> <cwd> <message>"), "{help}");
    assert!(help.contains("relay send agy <conversation id or title> <message>"), "{help}");
}
