use super::super::session::config_dir;

#[test]
fn an_unset_dir_defaults_to_dot_claude_in_home() {
    let home = std::env::temp_dir().join("relay-home");
    let expected = home.join(".claude");
    assert_eq!(config_dir(None, Some(home.clone())).unwrap(), expected.to_string_lossy());
}

#[test]
fn an_empty_dir_counts_as_unset() {
    let home = std::env::temp_dir().join("relay-home");
    let expected = home.join(".claude");
    assert_eq!(config_dir(Some(String::new()), Some(home)).unwrap(), expected.to_string_lossy());
}
