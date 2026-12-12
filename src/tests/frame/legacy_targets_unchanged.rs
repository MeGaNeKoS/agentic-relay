use super::*;
use crate::identity::Mode;
use crate::protocol::Target;

fn claude_caller() -> Caller {
    Caller {
        identity: Identity::Claude { session_id: "s1".into(), config_dir: "C:/cfg".into() },
        name: Some("planner".into()),
        mode: Some(Mode::Bypass),
    }
}

#[test]
fn an_agy_bound_frame_keeps_the_spaced_address_and_has_no_mode() {
    let frame = render_for(&Target::Agy { id_or_title: "t".into() }, "m-1", None, &claude_caller(), "hello");

    assert_eq!(frame, render("m-1", &claude_caller().identity, Some("planner"), "hello"));
    assert!(frame.starts_with("<cross-session-message id=\"m-1\" from=\"claude s1\" from-name=\"planner\" from-config-dir=\"C:/cfg\">\n"), "{frame}");
    assert!(!frame.contains("from-mode"), "{frame}");
}

#[test]
fn a_codex_bound_frame_keeps_the_spaced_address_and_has_no_mode() {
    let frame = render_for(&Target::CodexId { thread_id: "t".into() }, "m-1", None, &claude_caller(), "hello");

    assert_eq!(frame, render("m-1", &claude_caller().identity, Some("planner"), "hello"));
    assert!(!frame.contains("from-mode"), "{frame}");
}

#[test]
fn an_agy_bound_reply_keeps_the_in_reply_to_attribute_and_stays_parseable() {
    let frame = render_for(&Target::Agy { id_or_title: "t".into() }, "r-1", Some("m-9"), &claude_caller(), "answer");

    assert_eq!(frame, render_reply("r-1", "m-9", &claude_caller().identity, Some("planner"), "answer"));
    assert!(is_reply(&frame));
    assert_eq!(extract_id(&frame), Some("r-1"));
    assert_eq!(
        extract_reply_metadata(&frame),
        Some(("r-1", Target::Claude { session_id: "s1".into(), config_dir: "C:/cfg".into() }))
    );
}
