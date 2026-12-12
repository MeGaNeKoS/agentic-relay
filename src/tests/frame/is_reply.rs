use super::*;

#[test]
fn a_frame_with_in_reply_to_is_a_reply() {
    let frame = "<cross-session-message id=\"r-1\" in-reply-to=\"m-9\" from=\"claude s\">\nx\n</cross-session-message>";
    assert!(is_reply(frame));
    assert!(!is_reply("<cross-session-message id=\"m-9\" from=\"claude s\">\nx\n</cross-session-message>"));
}
