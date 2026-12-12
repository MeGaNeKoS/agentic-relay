use super::super::discover::{dir_holding_session, dir_with_pid};
use super::{alive_except, write_session};

#[test]
fn a_session_id_held_by_no_dir_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sessions")).unwrap();
    write_session(&dir.path().join("sessions"), 7, "s1", 70, "sock");
    let dirs = vec![dir.path().to_string_lossy().into_owned(), "C:/absent".to_string()];

    assert_eq!(dir_holding_session(&dirs, "other", alive_except(&[])), None);
}

#[test]
fn a_session_file_whose_process_is_gone_does_not_count() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sessions")).unwrap();
    write_session(&dir.path().join("sessions"), 7, "s1", 70, "sock");
    let dirs = vec![dir.path().to_string_lossy().into_owned()];

    assert_eq!(dir_holding_session(&dirs, "s1", alive_except(&[7])), None);
}

#[test]
fn a_pid_with_no_session_file_in_any_dir_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sessions")).unwrap();
    let dirs = vec![dir.path().to_string_lossy().into_owned()];

    assert_eq!(dir_with_pid(&dirs, 7), None);
}
