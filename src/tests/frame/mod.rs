use super::*;

mod extract_metadata;
mod extract_metadata_claude_without_dir;
mod extract_metadata_dir;
mod from_name;
mod legacy_targets_unchanged;
mod is_reply;
mod reply_render;
mod split_frames;
mod split_unclosed;
mod strict_envelope;
mod strict_envelope_omissions;
mod strict_parser_regex;
mod strict_reply_id;
mod unnamed;

#[test]
fn starts_with_the_message_id_and_carries_the_reply_address() {
    let frame = render("id-1", &Identity::Codex { thread_id: "th".into() }, None, "hello");
    assert!(frame.starts_with("<cross-session-message id=\"id-1\" from=\"codex th\">"));
    assert!(frame.contains("\nhello\n"));
}

#[test]
fn different_ids_give_different_frames_for_the_same_text() {
    let sender = Identity::Claude { session_id: "s".into(), config_dir: "C:/cfg".into() };
    assert_ne!(render("a", &sender, None, "x"), render("b", &sender, None, "x"));
}

#[test]
fn an_agy_sender_renders_its_conversation_address() {
    let sender = Identity::Agy { conversation_id: "conv-123".into() };
    let frame = render("id-2", &sender, None, "test");
    assert!(frame.starts_with("<cross-session-message id=\"id-2\" from=\"agy conv-123\">"));
}
