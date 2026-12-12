use super::*;
use std::path::Path;

#[test]
fn install_writes_a_quoted_stop_command_and_keeps_other_entries() {
    let dir = TempDir::new().unwrap();
    let path = hooks_in(&dir);
    fs::write(&path, r#"{"other": {"Stop": []}}"#).unwrap();

    install_at(&path, Path::new(r"C:\Program Files\relay\relay.exe")).unwrap();

    let root: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        root["relay"]["Stop"][0]["command"],
        "\"C:/Program Files/relay/relay.exe\" agy-stop"
    );
    assert_eq!(root["relay"]["Stop"][0]["type"], "command");
    assert_eq!(root["relay"]["Stop"][0]["timeout"], 30);
    assert_eq!(root["other"], serde_json::json!({"Stop": []}));
}
