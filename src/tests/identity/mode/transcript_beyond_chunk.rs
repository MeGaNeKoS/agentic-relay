use super::super::latest_mode_value;
use super::*;

#[test]
fn a_record_far_before_the_end_is_found_across_read_chunks() {
    let dir = tempfile::tempdir().unwrap();
    let filler = format!(r#"{{"type":"assistant","message":{{"content":"{}"}}}}"#, "x".repeat(100_000));
    let mut lines = vec![mode_record("bypassPermissions")];
    lines.extend(std::iter::repeat_n(filler, 8));
    let path = write_transcript(dir.path(), "s1", &lines);

    assert_eq!(latest_mode_value(&path).as_deref(), Some("bypassPermissions"));
}

#[test]
fn a_record_split_by_a_chunk_boundary_is_read_whole() {
    let dir = tempfile::tempdir().unwrap();
    let filler = format!(r#"{{"type":"assistant","message":{{"content":"{}"}}}}"#, "y".repeat(262_000));
    let path = write_transcript(dir.path(), "s1", &[user_entry("dontAsk"), filler]);

    assert_eq!(latest_mode_value(&path).as_deref(), Some("dontAsk"));
}
