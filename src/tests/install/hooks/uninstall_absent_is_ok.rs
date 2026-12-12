use super::*;

#[test]
fn uninstall_with_no_hooks_file_creates_nothing() {
    let dir = TempDir::new().unwrap();
    let path = hooks_in(&dir);

    uninstall_at(&path).unwrap();

    assert!(!path.exists());
}
