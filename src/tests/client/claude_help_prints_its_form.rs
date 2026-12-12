use super::*;

#[test]
fn claude_help_prints_its_form() {
    let help = parse(&["send", "claude", "-h"]).err().unwrap().to_string();
    assert!(help.contains("relay send claude <session id> <message>"), "{help}");
}
