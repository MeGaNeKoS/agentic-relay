use super::*;
use crate::transport::agy::log::*;

#[test]
fn a_log_without_a_selection_line_names_no_label() {
    let dir = tempfile::tempdir().unwrap();
    write_cli_log_selecting(dir.path(), "cli-1.log", 100, 10001, None, &[]);

    let parsed = parse_log_file(&dir.path().join("cli-1.log")).unwrap().unwrap();

    assert_eq!(parsed.selected_label, None);
}
