use super::*;

#[test]
fn split_fails_on_a_frame_without_its_closing_tag() {
    let content = "<cross-session-message id=\"a\" from=\"claude s\">\n1";

    assert!(split(content).is_err());
}
