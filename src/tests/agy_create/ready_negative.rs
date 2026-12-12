use super::*;

fn ready(header: bool, selection: bool, stream_id: Option<&str>) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("cli-relay-1.log");
    let start = write_log(&log, header, selection, stream_id);
    ready_conversation(dir.path(), &log, |_| Ok(Some(start))).unwrap()
}

#[test]
fn a_missing_log_is_not_ready() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("cli-relay-1.log");
    assert_eq!(ready_conversation(dir.path(), &log, |_| Ok(Some(0))).unwrap(), None);
}

#[test]
fn a_log_without_the_process_header_is_not_ready() {
    assert_eq!(ready(false, true, Some(CONVERSATION_ID)), None);
}

#[test]
fn a_log_without_the_conversation_stream_is_not_ready() {
    assert_eq!(ready(true, true, None), None);
}

#[test]
fn a_log_without_the_model_selection_is_not_ready() {
    assert_eq!(ready(true, false, Some(CONVERSATION_ID)), None);
}

#[test]
fn a_conversation_id_cut_short_by_a_partial_write_is_not_ready() {
    assert_eq!(ready(true, true, Some("5289ed17-c61a-40c5")), None);
}
