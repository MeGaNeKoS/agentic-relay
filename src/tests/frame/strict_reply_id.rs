use super::strict_envelope::claude_target;
use super::*;

fn codex() -> Caller {
    Caller { identity: Identity::Codex { thread_id: "th".into() }, name: None, mode: None }
}

#[test]
fn a_claude_bound_reply_includes_the_id_it_answers() {
    let frame = render_for(&claude_target(), "r-1", Some("5b0c1a2e-0000-4000-8000-000000000001"), &codex(), "answer");

    assert_eq!(
        frame,
        "<cross-session-message from=\"codex:th\">\nmessage-id: r-1\nin-reply-to: 5b0c1a2e-0000-4000-8000-000000000001\nanswer\n</cross-session-message>"
    );
}

#[test]
fn a_claude_bound_first_message_has_no_reply_line() {
    let frame = render_for(&claude_target(), "r-1", None, &codex(), "answer");

    assert!(!frame.contains("in-reply-to"), "{frame}");
    assert!(frame.ends_with("\nanswer\n</cross-session-message>"), "{frame}");
}
