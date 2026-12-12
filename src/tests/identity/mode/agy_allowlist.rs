use super::super::{Mode, agy_mode};

#[test]
fn always_proceed_is_bypass() {
    assert_eq!(agy_mode("always-proceed"), Some(Mode::Bypass));
}

#[test]
fn request_review_and_strict_are_prompting() {
    assert_eq!(agy_mode("request-review"), Some(Mode::Prompting));
    assert_eq!(agy_mode("strict"), Some(Mode::Prompting));
}
