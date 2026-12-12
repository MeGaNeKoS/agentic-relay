use super::*;
use std::path::Path;

#[test]
fn install_creates_nothing_when_the_agy_config_dir_is_absent() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("missing").join("hooks.json");

    install_at(&path, Path::new("relay.exe")).unwrap();

    assert!(!path.exists());
    assert!(!dir.path().join("missing").exists());
}
