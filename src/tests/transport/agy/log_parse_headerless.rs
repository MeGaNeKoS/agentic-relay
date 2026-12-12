use crate::transport::agy::log::*;

#[test]
fn log_without_a_process_header_is_not_a_process() {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("cli-empty.log");
    std::fs::write(&log_path, "").unwrap();

    assert_eq!(parse_log_file(&log_path).unwrap(), None);
    assert!(list_process_logs(dir.path()).unwrap().is_empty());
}
