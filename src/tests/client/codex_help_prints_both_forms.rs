use super::*;

#[test]
fn codex_help_prints_both_forms() {
    let help = parse(&["send", "codex", "-h"]).err().unwrap().to_string();
    assert!(help.contains("relay send codex <thread id> <message>"), "{help}");
    assert!(help.contains("relay send codex <name> <cwd> <message>"), "{help}");
}
