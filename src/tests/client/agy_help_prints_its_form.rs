use super::*;

#[test]
fn agy_help_prints_its_form() {
    let help = parse(&["send", "agy", "-h"]).err().unwrap().to_string();
    assert!(help.contains("relay send agy <conversation id or title> <message>"), "{help}");
}
