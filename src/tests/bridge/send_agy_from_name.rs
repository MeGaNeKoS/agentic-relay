use std::sync::Arc;

use anyhow::Result;
use serde_json::json;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

struct NamedAgyCaller;

impl CallerEnvironment for NamedAgyCaller {
    fn ancestry(&self, pid: u32) -> Result<Vec<Ancestor>> {
        ClaudeCallerEnvironment.ancestry(pid)
    }

    fn claude_session(&self, _pid: u32, _config_dir: &str) -> Result<Option<SessionFile>> {
        Ok(None)
    }

    fn codex_daemon(&self) -> Result<Ancestor> {
        ClaudeCallerEnvironment.codex_daemon()
    }

    fn agy_process(&self, _conversation_id: &str) -> Result<Ancestor> {
        Ok(Ancestor { pid: CALLER_PID, start: 500 })
    }

    fn agy_title(&self, conversation_id: &str) -> Result<Option<String>> {
        Ok((conversation_id == "agy-conv-1").then(|| "my agy task".to_string()))
    }
}

#[tokio::test]
async fn an_agy_sender_with_title_puts_from_name_in_the_delivered_frame() {
    let codex = Arc::new(FakeCodex::default());
    codex.on("thread/resume", Ok(idle())).on("turn/start", Ok(json!({"turn": {"id": "u1"}}))).on("thread/unsubscribe", Ok(json!({})));
    let bridge = bridge(&codex, Arc::new(NamedAgyCaller));

    let caller = vec![Candidate::Agy { conversation_id: "agy-conv-1".into() }];

    let outcome = bridge.send(1, MESSAGE_ID, &caller, &Target::CodexId { thread_id: "t1".into() }, "hello from agy").await;

    assert_eq!(outcome, Outcome::codex("started"));
    let text = codex.params_of("turn/start")[0]["input"][0]["text"].as_str().unwrap().to_string();
    assert!(text.starts_with(&format!("<cross-session-message id=\"{MESSAGE_ID}\" from=\"agy agy-conv-1\" from-name=\"my agy task\">")), "{text}");
}
