use super::*;

#[test]
fn a_live_process_with_stream_and_model_yields_the_conversation_id() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("cli-relay-1.log");
    let start = write_log(&log, true, true, Some(CONVERSATION_ID));

    let ready = ready_conversation(dir.path(), &log, |pid| Ok((pid == PID).then_some(start))).unwrap();

    assert_eq!(ready.as_deref(), Some(CONVERSATION_ID));
}
