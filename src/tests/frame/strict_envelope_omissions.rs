use super::strict_envelope::claude_target;
use super::*;

#[test]
fn a_claude_bound_frame_has_no_id_reply_or_config_dir_attribute() {
    let sender = Caller { identity: Identity::Claude { session_id: "s1".into(), config_dir: "C:/cfg".into() }, name: Some("planner".into()), mode: None };
    let frame = render_for(&claude_target(), "m-1", Some("m-0"), &sender, "hello");
    let header = frame.lines().next().unwrap();

    for attribute in [" id=", " in-reply-to=", " from-config-dir=", " from-session=", " hop-chain="] {
        assert!(!header.contains(attribute), "{header}");
    }
}

#[test]
fn an_absent_name_and_an_absent_mode_are_omitted() {
    let sender = Caller { identity: Identity::Codex { thread_id: "t".into() }, name: None, mode: None };
    let frame = render_for(&claude_target(), "m-1", None, &sender, "x");

    assert_eq!(frame.lines().next().unwrap(), "<cross-session-message from=\"codex:t\">");
}
