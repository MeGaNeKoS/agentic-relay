use super::*;

#[test]
fn split_returns_each_frame_and_drops_the_text_between_them() {
    let content = "hello\n<cross-session-message id=\"a\" from=\"claude s\">\n1\n</cross-session-message>\nbetween\n<cross-session-message id=\"b\" from=\"claude s\">\n2\n</cross-session-message>";

    let frames = split(content).unwrap();

    assert_eq!(frames.len(), 2);
    assert_eq!(extract_id(frames[0]), Some("a"));
    assert_eq!(extract_id(frames[1]), Some("b"));
}
