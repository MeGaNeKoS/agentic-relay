use super::super::discover::{dir_holding_session, dir_with_pid};
use super::{alive_except, write_session};

fn two_dirs() -> (tempfile::TempDir, tempfile::TempDir, Vec<String>) {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(a.path().join("sessions")).unwrap();
    std::fs::create_dir_all(b.path().join("sessions")).unwrap();
    let dirs = vec![a.path().to_string_lossy().into_owned(), b.path().to_string_lossy().into_owned()];
    (a, b, dirs)
}

#[test]
fn a_live_session_in_a_later_dir_is_found() {
    let (_a, b, dirs) = two_dirs();
    write_session(&b.path().join("sessions"), 7, "s1", 70, "sock");

    assert_eq!(dir_holding_session(&dirs, "s1", alive_except(&[])), Some(dirs[1].clone()));
}

#[test]
fn the_dir_holding_a_pid_file_is_found() {
    let (a, _b, dirs) = two_dirs();
    write_session(&a.path().join("sessions"), 7, "s1", 70, "sock");

    assert_eq!(dir_with_pid(&dirs, 7), Some(dirs[0].clone()));
}
