use super::*;
use crate::transport::agy::log::*;

#[test]
fn log_parser_extracts_pid_http_port_and_active_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("cli-20261009_095037.log");
    write_cli_log(
        dir.path(),
        "cli-20261009_095037.log",
        69088,
        19511,
        Some("e373647e-a3ea-4811-b08a-9c474187410f"),
    );

    let parsed = parse_log_file(&log_path).unwrap().unwrap();
    assert_eq!(parsed.pid, 69088);
    assert_eq!(parsed.http_port, 19511);
    assert_eq!(
        parsed.active_conversation_id.as_deref(),
        Some("e373647e-a3ea-4811-b08a-9c474187410f")
    );
}
