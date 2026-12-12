use super::*;
use crate::identity::Mode;
use crate::protocol::Target;

pub(super) fn claude_target() -> Target {
    Target::Claude { session_id: "r1".into(), config_dir: "C:/cfg".into() }
}

fn agy_caller(name: Option<&str>, mode: Option<Mode>) -> Caller {
    Caller { identity: Identity::Agy { conversation_id: "conv-1".into() }, name: name.map(String::from), mode }
}

#[test]
fn a_claude_bound_frame_carries_from_then_from_name_then_from_mode() {
    let frame = render_for(&claude_target(), "m-1", None, &agy_caller(Some("refactor plan"), Some(Mode::Bypass)), "hello");

    assert_eq!(
        frame,
        "<cross-session-message from=\"agy:conv-1\" from-name=\"refactor plan\" from-mode=\"bypass\">\nmessage-id: m-1\nhello\n</cross-session-message>"
    );
}

#[test]
fn a_prompting_sender_is_stamped_prompting() {
    let frame = render_for(&claude_target(), "m-1", None, &agy_caller(None, Some(Mode::Prompting)), "hello");

    assert_eq!(frame, "<cross-session-message from=\"agy:conv-1\" from-mode=\"prompting\">\nmessage-id: m-1\nhello\n</cross-session-message>");
}

#[test]
fn a_claude_sender_is_addressed_by_its_session_id_without_a_space() {
    let sender = Caller { identity: Identity::Claude { session_id: "s1".into(), config_dir: "C:/cfg".into() }, name: None, mode: None };
    let frame = render_for(&claude_target(), "m-1", None, &sender, "hello");

    assert_eq!(frame, "<cross-session-message from=\"claude:s1\">\nmessage-id: m-1\nhello\n</cross-session-message>");
}

#[test]
fn a_codex_sender_is_addressed_by_its_thread_id() {
    let sender = Caller { identity: Identity::Codex { thread_id: "th-1".into() }, name: Some("worker".into()), mode: None };
    let frame = render_for(&claude_target(), "m-1", None, &sender, "hello");

    assert_eq!(frame, "<cross-session-message from=\"codex:th-1\" from-name=\"worker\">\nmessage-id: m-1\nhello\n</cross-session-message>");
}

#[test]
fn an_id_outside_the_allowed_characters_is_percent_encoded() {
    let sender = Caller { identity: Identity::Agy { conversation_id: "a b\"c".into() }, name: None, mode: None };
    let frame = render_for(&claude_target(), "m-1", None, &sender, "hello");

    assert!(frame.starts_with("<cross-session-message from=\"agy:a%20b%22c\">\n"), "{frame}");
}
