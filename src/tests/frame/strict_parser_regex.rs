use super::strict_envelope::claude_target;
use super::*;
use crate::identity::{Mode, clean_display_name};
use regex::Regex;

const PARSER: &str = r#"^<cross-session-message( from="[A-Za-z0-9%:_/.\-]+")?( from-session="[^"<>\n\r]+")?( hop-chain="[^"<>\n\r]+")?( from-name="[^"<>\n\r]+")?( from-mode="(bypass|prompting)")?( from-plugin="[^"<>\n\r]+")?>\n([\s\S]*)\n</cross-session-message>$"#;

fn rerender(captures: &regex::Captures) -> String {
    let attribute = |index: usize| captures.get(index).map(|m| m.as_str()).unwrap_or("");
    format!("<cross-session-message{}{}{}{}{}{}>\n{}\n</cross-session-message>", attribute(1), attribute(2), attribute(3), attribute(4), attribute(5), attribute(7), attribute(8))
}

fn adversarial_names() -> Vec<String> {
    vec![
        "x".repeat(200),
        "\u{3042}".repeat(65),
        "  padded  ".to_string(),
        "\t\u{00A0}edge\u{3000}\n".to_string(),
        "zero\u{200B}width\u{200D}joiner\u{FEFF}\u{202E}rtl".to_string(),
        "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466} family".to_string(),
        format!("{}\u{200D}", "\u{1F468}\u{200D}\u{1F469}".repeat(40)),
        "quote\"angle<name>".to_string(),
    ]
}

#[test]
fn the_binarys_parser_accepts_every_adversarial_name_and_the_rerender_is_byte_identical() {
    let parser = Regex::new(PARSER).unwrap();
    let mut accepted = 0;

    for raw in adversarial_names() {
        let Some(name) = clean_display_name(&raw) else { continue };
        let sender = Caller { identity: Identity::Agy { conversation_id: "conv-1".into() }, name: Some(name), mode: Some(Mode::Bypass) };
        let frame = render_for(&claude_target(), "m-1", Some("m-0"), &sender, "line one\nline two");

        let captures = parser.captures(&frame).unwrap_or_else(|| panic!("parser rejected {frame:?}"));
        assert_eq!(rerender(&captures), frame);
        assert_eq!(&captures[8], "message-id: m-1\nin-reply-to: m-0\nline one\nline two");
        accepted += 1;
    }

    assert!(accepted >= 6, "{accepted}");
}

#[test]
fn the_parser_reads_back_the_sender_address_name_and_mode() {
    let parser = Regex::new(PARSER).unwrap();
    let sender = Caller { identity: Identity::Claude { session_id: "s1".into(), config_dir: "C:/cfg".into() }, name: Some("planner".into()), mode: Some(Mode::Prompting) };
    let frame = render_for(&claude_target(), "m-1", None, &sender, "hi");

    let captures = parser.captures(&frame).unwrap();
    assert_eq!(&captures[1], " from=\"claude:s1\"");
    assert_eq!(&captures[4], " from-name=\"planner\"");
    assert_eq!(&captures[6], "prompting");
}

#[test]
fn the_legacy_frame_does_not_match_the_parser() {
    let parser = Regex::new(PARSER).unwrap();
    let frame = render("m-1", &Identity::Agy { conversation_id: "conv-1".into() }, None, "hi");

    assert!(!parser.is_match(&frame), "{frame}");
}
