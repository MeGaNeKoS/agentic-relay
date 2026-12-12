use super::*;

fn decode(block: &[u16]) -> Vec<String> {
    block.split(|&c| c == 0).filter(|entry| !entry.is_empty()).map(String::from_utf16_lossy).collect()
}

#[test]
fn the_callers_identities_are_dropped_whatever_their_case() {
    let vars = [
        ("CLAUDE_PID", "1"),
        ("claude_code_session_id", "s"),
        ("CODEX_THREAD_ID", "t"),
        ("ANTIGRAVITY_CONVERSATION_ID", "c"),
        ("KEEP", "yes"),
    ]
    .map(|(name, value)| (OsString::from(name), OsString::from(value)));

    assert_eq!(decode(&environment_block(vars.into_iter())), vec!["KEEP=yes".to_string()]);
}
