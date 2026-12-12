use super::super::{Mode, claude_mode};

#[test]
fn bypass_permissions_is_bypass() {
    assert_eq!(claude_mode("bypassPermissions"), Some(Mode::Bypass));
}

#[test]
fn default_accept_edits_auto_and_dont_ask_are_prompting() {
    for value in ["default", "acceptEdits", "auto", "dontAsk"] {
        assert_eq!(claude_mode(value), Some(Mode::Prompting), "{value}");
    }
}
