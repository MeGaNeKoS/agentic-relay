use super::*;
use std::path::Path;

#[test]
fn install_fails_when_the_hooks_file_is_not_an_object() {
    let dir = TempDir::new().unwrap();
    let path = hooks_in(&dir);
    fs::write(&path, "[]").unwrap();

    let err = install_at(&path, Path::new("relay.exe")).unwrap_err();

    assert_eq!(err.to_string(), format!("{} is not a JSON object", path.display()));
    assert_eq!(fs::read_to_string(&path).unwrap(), "[]");
}
