use super::*;

#[test]
fn a_claude_frame_without_a_config_dir_has_no_reply_target() {
    let frame = "<cross-session-message id=\"m-1\" from=\"claude sess-1\">\nhi\n</cross-session-message>";
    assert!(extract_reply_metadata(frame).is_none());
}
