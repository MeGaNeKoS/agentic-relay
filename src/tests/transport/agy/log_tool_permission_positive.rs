use crate::transport::agy::log::*;

fn write_log(dir: &std::path::Path, settings_lines: &[&str]) -> std::path::PathBuf {
    let mut lines = vec![
        "I1018 16:13:40.225392      66 server.go:1709] Starting language server process with pid 4242".to_string(),
        "I1018 16:13:40.300000      66 server.go:1800] Language server listening on random port at 51000 for HTTP".to_string(),
    ];
    lines.extend(settings_lines.iter().map(|l| l.to_string()));
    let path = dir.join("cli-1.log");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    path
}

#[test]
fn the_settings_line_names_the_tool_permission() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_log(dir.path(), &["I1018 16:13:40.885354       1 cli_setting_manager.go:92] CLI settings initialized: permissions=<nil>, toolPermission=always-proceed"]);

    assert_eq!(parse_log_file(&path).unwrap().unwrap().tool_permission.as_deref(), Some("always-proceed"));
}

#[test]
fn the_last_settings_line_wins() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_log(
        dir.path(),
        &[
            "I1018 16:13:40.1 1 cli_setting_manager.go:92] CLI settings initialized: permissions=<nil>, toolPermission=strict",
            "I1018 16:13:41.1 1 cli_setting_manager.go:92] CLI settings initialized: permissions=<nil>, toolPermission=request-review",
        ],
    );

    assert_eq!(parse_log_file(&path).unwrap().unwrap().tool_permission.as_deref(), Some("request-review"));
}
