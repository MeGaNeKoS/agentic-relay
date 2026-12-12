use super::*;
use std::path::Path;

#[test]
fn install_fails_and_leaves_a_malformed_hooks_file_untouched() {
    let dir = TempDir::new().unwrap();
    let path = hooks_in(&dir);
    fs::write(&path, "{ not json").unwrap();

    let err = install_at(&path, Path::new("relay.exe")).unwrap_err();

    assert!(err.to_string().starts_with("parsing "));
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");
}
