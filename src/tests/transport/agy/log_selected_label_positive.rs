use super::*;
use crate::transport::agy::log::*;

#[test]
fn the_last_selection_line_names_the_selected_label() {
    let dir = tempfile::tempdir().unwrap();
    write_cli_log_selecting(
        dir.path(),
        "cli-1.log",
        100,
        10001,
        None,
        &["Gemini 3.8 Flash (Medium)", "Gemini 3.8 Flash (High)"],
    );

    let parsed = parse_log_file(&dir.path().join("cli-1.log")).unwrap().unwrap();

    assert_eq!(parsed.selected_label.as_deref(), Some("Gemini 3.8 Flash (High)"));
}
