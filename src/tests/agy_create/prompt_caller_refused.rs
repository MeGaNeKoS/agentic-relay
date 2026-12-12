use super::*;

#[tokio::test]
async fn a_caller_that_cannot_be_verified_gets_no_prompt() {
    let stranger = vec![Candidate::Claude { pid: 999, session_id: "x".into(), config_dir: CALLER_CONFIG_DIR.into() }];

    let err = opening_prompt("Review the parser.", &stranger, 1, &ClaudeCaller, &NoCodex).await.unwrap_err().to_string();

    assert!(err.starts_with("caller refused"), "{err}");
}

#[tokio::test]
async fn a_caller_in_another_config_dir_is_not_found() {
    let elsewhere = vec![Candidate::Claude { pid: CALLER_PID, session_id: "lead-session".into(), config_dir: "C:/Users/me/.claude".into() }];

    let err = opening_prompt("Review the parser.", &elsewhere, 1, &ClaudeCaller, &NoCodex).await.unwrap_err().to_string();

    assert!(err.contains("no session file in C:/Users/me/.claude"), "{err}");
}
