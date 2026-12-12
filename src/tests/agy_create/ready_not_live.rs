use super::*;

#[test]
fn a_conversation_whose_process_is_gone_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("cli-relay-1.log");
    write_log(&log, true, true, Some(CONVERSATION_ID));

    let err = ready_conversation(dir.path(), &log, |_| Ok(None)).unwrap_err();

    assert!(err.to_string().contains("no live agy process"), "{err:#}");
}
