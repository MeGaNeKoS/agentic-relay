use super::super::claude_mode;

#[test]
fn plan_an_unknown_value_and_an_empty_value_get_no_stamp() {
    for value in ["plan", "bypass", "BypassPermissions", "yolo", ""] {
        assert_eq!(claude_mode(value), None, "{value:?}");
    }
}
