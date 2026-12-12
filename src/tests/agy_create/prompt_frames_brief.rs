use super::*;

#[tokio::test]
async fn the_prompt_is_the_brief_framed_as_a_message_from_the_verified_caller() {
    let prompt = opening_prompt("Review the parser.", &lead(), 1, &ClaudeCaller, &NoCodex).await.unwrap();

    let (id, target) = frame::extract_reply_metadata(&prompt).unwrap();
    assert!(uuid::Uuid::parse_str(id).is_ok(), "{id}");
    assert_eq!(target, crate::protocol::Target::Claude { session_id: "lead-session".into(), config_dir: CALLER_CONFIG_DIR.into() });
    assert!(prompt.contains("from-name=\"planner\""), "{prompt}");
    assert!(prompt.ends_with("\nReview the parser.\n</cross-session-message>"), "{prompt}");
    assert!(!frame::is_reply(&prompt));
}

#[tokio::test]
async fn the_prompt_holds_nothing_but_the_frame() {
    let prompt = opening_prompt("Review the parser.", &lead(), 1, &ClaudeCaller, &NoCodex).await.unwrap();

    assert!(prompt.starts_with("<cross-session-message "), "{prompt}");
    assert_eq!(frame::split(&prompt).unwrap(), vec![prompt.as_str()]);
}
