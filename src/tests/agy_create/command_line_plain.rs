use super::*;

#[test]
fn arguments_without_spaces_are_left_bare() {
    let line = command_line(&[OsStr::new("C:\\bin\\relay.exe"), OsStr::new("agy"), OsStr::new("--log-file"), OsStr::new("C:\\log\\cli-1.log")]);
    assert_eq!(line, "C:\\bin\\relay.exe agy --log-file C:\\log\\cli-1.log");
}
