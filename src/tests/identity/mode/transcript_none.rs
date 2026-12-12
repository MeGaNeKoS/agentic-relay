use super::super::{find_transcript, latest_mode_value};
use super::*;

#[test]
fn a_transcript_without_any_mode_record_has_no_value() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_transcript(dir.path(), "s1", &[assistant_entry(), r#"{"type":"user","message":{"content":"hi"}}"#.to_string()]);

    assert_eq!(latest_mode_value(&path), None);
}

#[test]
fn a_missing_file_and_a_missing_projects_dir_have_no_value() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(latest_mode_value(&dir.path().join("absent.jsonl")), None);
    assert_eq!(find_transcript(dir.path(), "s1"), None);
}

#[test]
fn a_mention_of_the_key_inside_message_text_is_not_a_record() {
    let dir = tempfile::tempdir().unwrap();
    let text = r#"{"type":"assistant","message":{"content":"set \"permissionMode\": \"bypassPermissions\""}}"#.to_string();
    let path = write_transcript(dir.path(), "s1", &[text]);

    assert_eq!(latest_mode_value(&path), None);
}

#[test]
fn another_sessions_transcript_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    write_transcript(dir.path(), "other", &[mode_record("bypassPermissions")]);

    assert_eq!(find_transcript(dir.path(), "s1"), None);
}
