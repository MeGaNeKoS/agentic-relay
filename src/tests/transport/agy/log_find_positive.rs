use super::*;
use crate::transport::agy::log::*;

#[test]
fn discovery_finds_live_process_matching_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "e373647e-a3ea-4811-b08a-9c474187410f";
    let start_1 = write_cli_log(dir.path(), "cli-1.log", 100, 10001, Some(cid));
    let _ = write_cli_log(dir.path(), "cli-2.log", 200, 10002, Some("other-conv"));

    let found = find_live_process_for_conversation(dir.path(), cid, |pid| {
        if pid == 100 {
            Ok(Some(start_1))
        } else {
            Ok(None)
        }
    })
    .unwrap();
    assert_eq!(found.pid, 100);
    assert_eq!(found.http_port, 10001);
    assert_eq!(found.proc_start, start_1);
}
