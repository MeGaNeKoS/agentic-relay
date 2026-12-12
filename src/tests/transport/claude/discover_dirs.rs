use super::super::discover::{config_dirs, parse_list};

#[test]
fn the_own_dir_comes_first_and_the_listed_dirs_follow() {
    let listed = vec!["C:/Users/me/.claude".to_string(), "C:/Users/me/.claude-kokage".to_string()];

    let dirs = config_dirs("C:/elsewhere", &listed);

    assert_eq!(dirs, vec!["C:/elsewhere".to_string(), "C:/Users/me/.claude".to_string(), "C:/Users/me/.claude-kokage".to_string()]);
}

#[test]
fn a_listed_dir_equal_to_the_own_dir_is_not_searched_twice() {
    let listed = vec!["C:/Users/me/.claude".to_string(), "C:/Users/me/.claude-kokage".to_string()];

    assert_eq!(config_dirs("C:/Users/me/.claude", &listed), listed);
}

#[test]
fn the_list_holds_one_absolute_dir_per_line_and_skips_blank_and_comment_lines() {
    let text = format!("# leads\n\n  {0}  \n{1}\n", std::env::temp_dir().join("a").display(), std::env::temp_dir().join("b").display());

    let dirs = parse_list(&text).unwrap();

    assert_eq!(dirs, vec![std::env::temp_dir().join("a").to_string_lossy().into_owned(), std::env::temp_dir().join("b").to_string_lossy().into_owned()]);
}
