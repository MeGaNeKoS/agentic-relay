use super::*;

#[test]
fn uninstall_removes_the_relay_key_and_keeps_other_entries() {
    let dir = TempDir::new().unwrap();
    let path = hooks_in(&dir);
    fs::write(&path, r#"{"relay": {"Stop": []}, "other": 1}"#).unwrap();

    uninstall_at(&path).unwrap();

    let root: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(root, serde_json::json!({"other": 1}));
}
