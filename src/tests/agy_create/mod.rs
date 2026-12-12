mod command_line_plain;
mod command_line_quoted;
mod environment_keeps_others;
mod environment_strips_identities;
mod ready_negative;
mod ready_not_live;
mod ready_positive;
mod prompt_caller_refused;
mod prompt_empty_brief;
mod prompt_frames_brief;
mod prompt_legacy_shape;

use super::*;
use crate::process::Ancestor;
use crate::transport::claude::SessionFile;
use crate::transport::codex::CallError;
use serde_json::Value;

pub(super) const CALLER_PID: u32 = 50;
pub(super) const CALLER_CONFIG_DIR: &str = "C:/Users/me/.claude-kokage";

pub(super) struct ClaudeCaller;

impl CallerEnvironment for ClaudeCaller {
    fn ancestry(&self, _pid: u32) -> Result<Vec<Ancestor>> {
        Ok(vec![Ancestor { pid: 1, start: 10 }, Ancestor { pid: CALLER_PID, start: 500 }])
    }

    fn claude_session(&self, pid: u32, config_dir: &str) -> Result<Option<SessionFile>> {
        Ok((pid == CALLER_PID && config_dir == CALLER_CONFIG_DIR).then(|| SessionFile {
            pid,
            session_id: "lead-session".into(),
            proc_start: 500,
            pid_domain: "win32:test".into(),
            messaging_socket_path: String::new(),
            name: Some("planner".into()),
        }))
    }

    fn codex_daemon(&self) -> Result<Ancestor> {
        bail!("no daemon")
    }

    fn agy_process(&self, _conversation_id: &str) -> Result<Ancestor> {
        bail!("no agy")
    }

    fn agy_title(&self, _conversation_id: &str) -> Result<Option<String>> {
        Ok(None)
    }
}

pub(super) struct NoCodex;

#[async_trait::async_trait]
impl CodexApi for NoCodex {
    async fn call(&self, method: &str, _params: Value) -> Result<Value, CallError> {
        panic!("unexpected call {method}");
    }

    async fn expect_turn_started(&self, _thread_id: &str) -> Result<crate::transport::codex::TurnStartedWaiter, CallError> {
        unreachable!("opening a prompt never starts turns")
    }

    async fn expect_turn_completed(&self, _turn_id: &str) -> Result<crate::transport::codex::TurnCompletedWaiter, CallError> {
        unreachable!("opening a prompt never watches turns")
    }
}

pub(super) fn lead() -> Vec<Candidate> {
    vec![Candidate::Claude { pid: CALLER_PID, session_id: "lead-session".into(), config_dir: CALLER_CONFIG_DIR.into() }]
}

pub(super) const CONVERSATION_ID: &str = "5289ed17-c61a-40c5-bd9c-2e40d2406adf";
pub(super) const PID: u32 = 36884;

/// Writes an agy CLI log and returns its file creation time.
pub(super) fn write_log(path: &Path, header: bool, selection: bool, stream_id: Option<&str>) -> u64 {
    let mut content = String::new();
    if header {
        content.push_str(&format!("I1010 16:06:25.059110      66 server.go:1631] Starting language server process with pid {PID}\n"));
        content.push_str("I1010 16:06:25.600205      66 server.go:657] Language server listening on random port at 8844 for HTTP\n");
    }
    if selection {
        content.push_str("I1010 16:06:27.193030     316 model_config_manager.go:328] Propagating selected model override to backend: label=\"Gemini 3.8 Flash (Medium)\"\n");
    }
    if let Some(id) = stream_id {
        content.push_str(&format!("I1010 16:06:27.304726     265 server.go:1287] Starting conversation update stream for {id}\n"));
    }
    std::fs::write(path, content).unwrap();
    let file = std::fs::File::open(path).unwrap();
    crate::transport::agy::log::file_creation_time(&file).unwrap()
}
