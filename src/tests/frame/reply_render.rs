use super::*;

#[test]
fn a_reply_names_the_frame_it_answers_before_the_sender() {
    let sender = Identity::Agy { conversation_id: "conv-1".into() };
    let frame = render_reply("r-1", "m-9", &sender, None, "answer");
    assert_eq!(
        frame,
        "<cross-session-message id=\"r-1\" in-reply-to=\"m-9\" from=\"agy conv-1\">\nanswer\n</cross-session-message>"
    );
}
