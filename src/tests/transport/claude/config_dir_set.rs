use std::path::PathBuf;

use super::super::session::{config_dir, sessions_dir};

#[test]
fn a_configured_dir_is_used_over_the_home_default() {
    let dir = std::env::temp_dir().join(".claude-other");
    let resolved = config_dir(Some(dir.to_string_lossy().into_owned()), Some(PathBuf::from("/home"))).unwrap();
    assert_eq!(resolved, dir.to_string_lossy());
}

#[test]
fn sessions_live_under_the_config_dir() {
    let dir = std::env::temp_dir().join(".claude-other");
    assert_eq!(sessions_dir(&dir.to_string_lossy()), dir.join("sessions"));
}
