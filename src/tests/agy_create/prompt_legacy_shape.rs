use super::*;

#[tokio::test]
async fn the_prompt_keeps_the_agy_bound_frame_shape() {
    let (prompt, _) = opening_prompt("Review the parser.", &lead(), 1, &ClaudeCaller, &NoCodex).await.unwrap();

    assert!(prompt.starts_with("<cross-session-message id=\""), "{prompt}");
    assert!(prompt.contains("\" from=\"claude lead-session\" from-name=\"planner\">"), "{prompt}");
    assert!(!prompt.contains("from-mode"), "{prompt}");
}
