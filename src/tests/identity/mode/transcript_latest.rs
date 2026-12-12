use super::super::{find_transcript, latest_mode_value};
use super::*;

#[test]
fn a_permission_mode_record_after_the_last_user_entry_wins() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_transcript(dir.path(), "s1", &[user_entry("default"), assistant_entry(), mode_record("bypassPermissions")]);

    assert_eq!(latest_mode_value(&path).as_deref(), Some("bypassPermissions"));
}

#[test]
fn a_user_entry_after_the_last_permission_mode_record_wins() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_transcript(dir.path(), "s1", &[mode_record("bypassPermissions"), assistant_entry(), user_entry("acceptEdits"), assistant_entry()]);

    assert_eq!(latest_mode_value(&path).as_deref(), Some("acceptEdits"));
}

#[test]
fn the_transcript_is_found_under_any_project_of_the_config_dir() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_transcript(dir.path(), "s1", &[mode_record("default")]);

    assert_eq!(find_transcript(dir.path(), "s1"), Some(path));
}

#[test]
fn a_file_without_a_final_newline_still_yields_its_last_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_transcript(dir.path(), "s1", &[]);
    std::fs::write(&path, format!("{}\n{}", assistant_entry(), mode_record("auto"))).unwrap();

    assert_eq!(latest_mode_value(&path).as_deref(), Some("auto"));
}
