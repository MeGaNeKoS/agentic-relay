mod accepted;
mod accepted_agy;
mod config_dir_found;
mod config_dir_other_refused;
mod named;
mod named_agy;
mod refused;
mod refused_agy;
mod thread_check;
mod title_error_refused;
mod unnamed;
mod unnamed_agy;

use std::sync::Mutex;

use anyhow::{Result, bail};
use serde_json::Value;

use crate::identity::CallerEnvironment;
use crate::process::Ancestor;
use crate::protocol::Candidate;
use crate::transport::claude::SessionFile;
use crate::transport::codex::{CallError, CodexApi};

pub(super) const CONFIG_DIR: &str = "C:/cfg";

pub(super) struct DirKeyedEnvironment {
    pub config_dir: &'static str,
    pub session: SessionFile,
}

impl CallerEnvironment for DirKeyedEnvironment {
    fn ancestry(&self, _pid: u32) -> Result<Vec<Ancestor>> {
        Ok(vec![ancestor(1, 10), ancestor(self.session.pid, self.session.proc_start)])
    }

    fn claude_session(&self, pid: u32, config_dir: &str) -> Result<Option<SessionFile>> {
        Ok((config_dir == self.config_dir && pid == self.session.pid).then(|| self.session.clone()))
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

pub(super) struct FakeEnvironment {
    pub chain: Vec<Ancestor>,
    pub sessions: Vec<SessionFile>,
    pub daemon: Option<Ancestor>,
    pub agy_proc: Option<Ancestor>,
    pub agy_title: Option<Result<Option<String>>>,
}

impl CallerEnvironment for FakeEnvironment {
    fn ancestry(&self, _pid: u32) -> Result<Vec<Ancestor>> {
        Ok(self.chain.clone())
    }

    fn claude_session(&self, pid: u32, _config_dir: &str) -> Result<Option<SessionFile>> {
        Ok(self.sessions.iter().find(|s| s.pid == pid).cloned())
    }

    fn codex_daemon(&self) -> Result<Ancestor> {
        match self.daemon {
            Some(daemon) => Ok(daemon),
            None => bail!("no live daemon"),
        }
    }

    fn agy_process(&self, _conversation_id: &str) -> Result<Ancestor> {
        match self.agy_proc {
            Some(proc) => Ok(proc),
            None => bail!("no live agy process"),
        }
    }

    fn agy_title(&self, _conversation_id: &str) -> Result<Option<String>> {
        match &self.agy_title {
            Some(Ok(title)) => Ok(title.clone()),
            Some(Err(e)) => bail!("{e:#}"),
            None => Ok(None),
        }
    }
}

pub(super) fn agy(conversation_id: &str) -> Candidate {
    Candidate::Agy { conversation_id: conversation_id.to_string() }
}

pub(super) fn ancestor(pid: u32, start: u64) -> Ancestor {
    Ancestor { pid, start }
}

pub(super) fn session(pid: u32, session_id: &str, proc_start: u64) -> SessionFile {
    SessionFile {
        pid,
        session_id: session_id.to_string(),
        proc_start,
        pid_domain: "win32:test".to_string(),
        messaging_socket_path: String::new(),
        name: None,
    }
}

pub(super) fn claude(pid: u32, session_id: &str) -> Candidate {
    Candidate::Claude { pid, session_id: session_id.to_string(), config_dir: CONFIG_DIR.to_string() }
}

pub(super) fn codex(thread_id: &str) -> Candidate {
    Candidate::Codex { thread_id: thread_id.to_string() }
}

pub(super) struct OneRead(pub(super) Mutex<Option<Result<Value, CallError>>>);

#[async_trait::async_trait]
impl CodexApi for OneRead {
    async fn call(&self, method: &str, _params: Value) -> Result<Value, CallError> {
        assert_eq!(method, "thread/read");
        self.0.lock().unwrap().take().expect("one read only")
    }

    async fn expect_turn_started(&self, _thread_id: &str) -> Result<crate::transport::codex::TurnStartedWaiter, CallError> {
        unreachable!("identity checks never start turns")
    }

    async fn expect_turn_completed(&self, _turn_id: &str) -> Result<crate::transport::codex::TurnCompletedWaiter, CallError> {
        unreachable!("identity checks never watch turns")
    }
}

pub(super) fn read_of(thread: Value) -> OneRead {
    OneRead(Mutex::new(Some(Ok(thread))))
}

pub(super) struct NoCalls;

#[async_trait::async_trait]
impl CodexApi for NoCalls {
    async fn call(&self, method: &str, _params: Value) -> Result<Value, CallError> {
        panic!("unexpected call {method}");
    }

    async fn expect_turn_started(&self, _thread_id: &str) -> Result<crate::transport::codex::TurnStartedWaiter, CallError> {
        unreachable!("identity checks never start turns")
    }

    async fn expect_turn_completed(&self, _turn_id: &str) -> Result<crate::transport::codex::TurnCompletedWaiter, CallError> {
        unreachable!("identity checks never watch turns")
    }
}
