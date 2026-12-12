use crate::transport::agy::log::*;

fn parse(extra: &[&str]) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    let mut lines = vec![
        "I1018 16:13:40.225392      66 server.go:1709] Starting language server process with pid 4242".to_string(),
        "I1018 16:13:40.300000      66 server.go:1800] Language server listening on random port at 51000 for HTTP".to_string(),
    ];
    lines.extend(extra.iter().map(|l| l.to_string()));
    let path = dir.path().join("cli-1.log");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    parse_log_file(&path).unwrap().unwrap().tool_permission
}

#[test]
fn a_log_without_the_settings_line_has_no_tool_permission() {
    assert_eq!(parse(&[]), None);
}

#[test]
fn the_key_on_a_line_that_is_not_the_settings_line_is_ignored() {
    assert_eq!(parse(&["I1018 16:13:40 1 other.go:1] toolPermission=always-proceed"]), None);
}

#[test]
fn an_empty_value_is_no_tool_permission() {
    assert_eq!(parse(&["I1018 16:13:40 1 cli_setting_manager.go:92] CLI settings initialized: permissions=<nil>, toolPermission="]), None);
}
