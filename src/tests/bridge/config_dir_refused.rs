use std::sync::Arc;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

#[tokio::test]
async fn a_caller_naming_a_config_dir_that_holds_no_session_file_is_refused() {
    let codex = Arc::new(FakeCodex::default());
    let bridge = bridge_for_claude_caller(&codex);
    let elsewhere = vec![Candidate::Claude { pid: CALLER_PID, session_id: CALLER_SESSION.into(), config_dir: "C:/cfg-elsewhere".into() }];

    let outcome = bridge.send(1, MESSAGE_ID, &elsewhere, &Target::CodexId { thread_id: "t1".into() }, "hi").await;

    let Outcome::Failed(reason) = outcome else { panic!("expected a failure, got {outcome:?}") };
    assert!(reason.starts_with("caller refused"), "{reason}");
    assert!(reason.contains("no session file in C:/cfg-elsewhere"), "{reason}");
    assert!(codex.calls().is_empty());
}
