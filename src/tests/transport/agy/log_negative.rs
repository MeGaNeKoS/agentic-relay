use super::*;
use crate::transport::agy::log::*;

#[test]
fn discovery_fails_when_no_process_owns_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let start_1 = write_cli_log(dir.path(), "cli-1.log", 100, 10001, Some("other-conv"));

    let err = find_live_process_for_conversation(dir.path(), "target-conv", |_| Ok(Some(start_1)))
        .unwrap_err();
    assert!(
        err.to_string().contains("no live agy process found"),
        "{err:#}"
    );
}

#[test]
fn discovery_fails_when_process_is_dead() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "target-conv";
    write_cli_log(dir.path(), "cli-1.log", 100, 10001, Some(cid));

    let err = find_live_process_for_conversation(dir.path(), cid, |_pid| Ok(None)).unwrap_err();
    assert!(
        err.to_string().contains("no live agy process found"),
        "{err:#}"
    );
}

#[test]
fn discovery_fails_when_pid_reused_with_different_start_time() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "target-conv";
    let start_1 = write_cli_log(dir.path(), "cli-1.log", 100, 10001, Some(cid));

    let err = find_live_process_for_conversation(dir.path(), cid, |_pid| {
        Ok(Some(start_1 + 100_000_000))
    })
    .unwrap_err();
    assert!(
        err.to_string().contains("no live agy process found"),
        "{err:#}"
    );
}

#[test]
fn discovery_fails_when_multiple_live_processes_own_same_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "target-conv";
    let start_1 = write_cli_log(dir.path(), "cli-1.log", 100, 10001, Some(cid));
    let start_2 = write_cli_log(dir.path(), "cli-2.log", 200, 10002, Some(cid));

    let err = find_live_process_for_conversation(dir.path(), cid, |pid| {
        if pid == 100 {
            Ok(Some(start_1))
        } else if pid == 200 {
            Ok(Some(start_2))
        } else {
            Ok(None)
        }
    })
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("multiple live agy processes own conversation"),
        "{err:#}"
    );
    assert!(
        err.to_string().contains("100") && err.to_string().contains("200"),
        "{err:#}"
    );
}
