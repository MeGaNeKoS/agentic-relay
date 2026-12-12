use super::super::discover::{config_dirs, parse_list};

#[test]
fn with_nothing_listed_only_the_own_dir_is_searched() {
    assert_eq!(config_dirs("C:/Users/me/.claude-kokage", &[]), vec!["C:/Users/me/.claude-kokage".to_string()]);
}

#[test]
fn an_empty_list_text_lists_no_dirs() {
    assert_eq!(parse_list("").unwrap(), Vec::<String>::new());
    assert_eq!(parse_list("# only a comment\n\n").unwrap(), Vec::<String>::new());
}

#[test]
fn a_relative_entry_fails_the_whole_list() {
    let err = parse_list("claude-work\n").unwrap_err().to_string();

    assert!(err.contains("not an absolute path"), "{err}");
}
