use super::*;

#[tokio::test]
async fn an_empty_brief_gets_no_prompt() {
    let err = opening_prompt("", &lead(), 1, &ClaudeCaller, &NoCodex).await.unwrap_err().to_string();
    assert!(err.contains("brief is empty"), "{err}");
}

#[tokio::test]
async fn a_blank_brief_gets_no_prompt() {
    let err = opening_prompt("  \n\t", &lead(), 1, &ClaudeCaller, &NoCodex).await.unwrap_err().to_string();
    assert!(err.contains("brief is empty"), "{err}");
}
