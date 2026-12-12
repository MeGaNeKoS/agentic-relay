use crate::transport::agy::log::*;

#[test]
fn log_parser_tracks_conversation_resume_and_stop() {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("cli-test.log");
    let content = "Starting language server process with pid 123\n\
         Language server listening on random port at 456 for HTTP\n\
         Starting conversation update stream for first-conv\n\
         Stopping conversation stream\n\
         Starting conversation update stream for second-conv\n";
    std::fs::write(&log_path, content).unwrap();

    let parsed = parse_log_file(&log_path).unwrap().unwrap();
    assert_eq!(parsed.active_conversation_id.as_deref(), Some("second-conv"));

    let stopped_content = format!("{content}Stopping conversation stream\n");
    std::fs::write(&log_path, stopped_content).unwrap();

    let parsed_stopped = parse_log_file(&log_path).unwrap().unwrap();
    assert_eq!(parsed_stopped.active_conversation_id, None);
}
