use std::sync::Arc;

use super::*;
use crate::outcome::Outcome;
use crate::protocol::Target;

#[tokio::test]
async fn a_claude_target_is_looked_up_in_the_config_dir_it_carries() {
    let config = tempfile::tempdir().unwrap();
    let sessions = config.path().join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let own_start = crate::process::start_time(std::process::id()).unwrap().unwrap();
    let session = json!({
        "pid": std::process::id(),
        "sessionId": "target-session",
        "procStart": own_start.to_string(),
        "pidDomain": "win32:test",
        "messagingSocketPath": "relay-test-no-socket",
    });
    std::fs::write(sessions.join(format!("{}.json", std::process::id())), session.to_string()).unwrap();
    let codex = Arc::new(FakeCodex::default());
    let bridge = bridge_for_claude_caller(&codex);
    let target = Target::Claude { session_id: "target-session".into(), config_dir: config.path().to_string_lossy().into_owned() };

    let outcome = bridge.send(1, MESSAGE_ID, &claude_caller(), &target, "hi").await;

    let Outcome::Failed(reason) = outcome else { panic!("expected a failure, got {outcome:?}") };
    assert!(!reason.starts_with("not reachable"), "{reason}");
    assert!(reason.contains("reading"), "{reason}");
}
