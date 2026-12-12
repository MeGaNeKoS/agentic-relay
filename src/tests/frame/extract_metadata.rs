use super::*;

#[test]
fn extracts_reply_metadata_for_claude() {
    let frame = "<cross-session-message id=\"m-1\" from=\"claude sess-1\" from-config-dir=\"C:/cfg\">\nhi\n</cross-session-message>";
    let id = extract_id(frame).unwrap();
    assert_eq!(id, "m-1");
}

#[test]
fn extracts_reply_metadata_for_codex() {
    let frame = "<cross-session-message id=\"m-2\" from=\"codex tid-2\" from-name=\"Worker\">\nhi\n</cross-session-message>";
    let id = extract_id(frame).unwrap();
    assert_eq!(id, "m-2");
}

#[test]
fn extracts_reply_metadata_for_agy() {
    let frame = "<cross-session-message id=\"m-3\" from=\"agy cid-3\">\nhi\n</cross-session-message>";
    let id = extract_id(frame).unwrap();
    assert_eq!(id, "m-3");
}
