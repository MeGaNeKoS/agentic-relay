use super::*;

#[test]
fn an_argument_with_spaces_is_quoted() {
    let line = command_line(&[OsStr::new("F:\\New folder\\relay.exe"), OsStr::new("agy")]);
    assert_eq!(line, "\"F:\\New folder\\relay.exe\" agy");
}

#[test]
fn a_trailing_backslash_is_doubled_inside_the_quotes() {
    assert_eq!(command_line(&[OsStr::new("C:\\a b\\")]), "\"C:\\a b\\\\\"");
}

#[test]
fn an_embedded_quote_is_escaped() {
    assert_eq!(command_line(&[OsStr::new("a\"b")]), "\"a\\\"b\"");
}

#[test]
fn an_empty_argument_is_kept_as_empty_quotes() {
    assert_eq!(command_line(&[OsStr::new("")]), "\"\"");
}
