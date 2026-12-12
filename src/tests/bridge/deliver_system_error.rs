use serde_json::json;

use super::super::codex_deliver::deliver;
use super::*;
use crate::outcome::Outcome;

const FRAME: &str = "<cross-session-message>hi</cross-session-message>";

#[tokio::test]
async fn system_error_thread_still_receives_the_message_as_a_turn() {
    let codex = FakeCodex::default();
    codex
        .on("thread/resume", Ok(resumed(json!({"type": "systemError"}), json!([]))))
        .on("turn/start", Ok(json!({"turn": {"id": "u1"}})))
        .on("thread/unsubscribe", Ok(json!({})));

    assert_eq!(deliver(&codex, "t1", MESSAGE_ID, FRAME).await.outcome, Outcome::codex("started"));

    assert_eq!(codex.methods(), ["thread/resume", "turn/start"]);
    let start = &codex.params_of("turn/start")[0];
    assert_eq!(start["threadId"], "t1");
    assert_eq!(start["clientUserMessageId"], MESSAGE_ID);
}
