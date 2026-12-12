use super::super::agy_mode;

#[test]
fn any_other_value_gets_no_stamp() {
    for value in ["", "auto", "always_proceed", "Always-Proceed", "<nil>"] {
        assert_eq!(agy_mode(value), None, "{value:?}");
    }
}
