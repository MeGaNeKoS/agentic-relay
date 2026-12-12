use super::*;
use crate::transport::agy::stop_hook::frames_in;

#[test]
fn frames_in_fails_on_a_frame_that_is_not_closed() {
    let content = "<cross-session-message id=\"m1\" from=\"claude s1\">\nhello";
    let input = record(3, "USER_EXPLICIT", "USER_INPUT", content);
    let turn = [&input];

    let err = frames_in(&turn).unwrap_err();

    assert!(format!("{err:#}").contains("not closed"), "{err:#}");
}
