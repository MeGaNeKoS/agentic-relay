use super::*;

#[test]
fn extracts_reply_metadata_for_claude() {
    let frame = "<cross-session-message id=\"m-1\" from=\"claude sess-1\" from-config-dir=\"C:/cfg\">\nhi\n</cross-session-message>";
    let (id, target) = extract_reply_metadata(frame).unwrap();
    assert_eq!(id, "m-1");
    assert_eq!(target, crate::protocol::Target::Claude { session_id: "sess-1".into(), config_dir: "C:/cfg".into() });
}

#[test]
fn extracts_reply_metadata_for_codex() {
    let frame = "<cross-session-message id=\"m-2\" from=\"codex tid-2\" from-name=\"Worker\">\nhi\n</cross-session-message>";
    let (id, target) = extract_reply_metadata(frame).unwrap();
    assert_eq!(id, "m-2");
    assert_eq!(target, crate::protocol::Target::CodexId { thread_id: "tid-2".into() });
}

#[test]
fn extracts_reply_metadata_for_agy() {
    let frame = "<cross-session-message id=\"m-3\" from=\"agy cid-3\">\nhi\n</cross-session-message>";
    let (id, target) = extract_reply_metadata(frame).unwrap();
    assert_eq!(id, "m-3");
    assert_eq!(target, crate::protocol::Target::Agy { id_or_title: "cid-3".into() });
}
