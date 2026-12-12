use super::*;
use crate::protocol::Target;
use crate::transport::agy::stop_hook::frames_in;

#[test]
fn frames_in_returns_the_non_reply_frames_of_the_turn() {
    let reply = "<cross-session-message id=\"r1\" in-reply-to=\"m0\" from=\"claude s9\">\nanswer\n</cross-session-message>";
    let content = format!("{FRAME}\n{reply}");
    let input = record(3, "USER_EXPLICIT", "USER_INPUT", &content);
    let turn = [&input];

    let frames = frames_in(&turn).unwrap();

    assert_eq!(
        frames,
        vec![(MESSAGE_ID.to_string(), Target::Claude { session_id: "s1".to_string(), config_dir: "C:/cfg".to_string() })]
    );
}
