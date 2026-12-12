use super::super::session::config_dir;

#[test]
fn a_relative_configured_dir_is_refused() {
    let err = config_dir(Some("relative/dir".into()), None).unwrap_err().to_string();
    assert!(err.contains("not an absolute path"), "{err}");
}

#[test]
fn an_unset_dir_without_a_home_is_refused() {
    assert!(config_dir(None, None).is_err());
}
