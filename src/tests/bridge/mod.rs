mod create_failures;
mod create_naming_timeout;
mod create_naming_wait;
mod create_order;
mod config_dir_refused;
mod config_dir_target_dir;
mod deliver_failures;
mod deliver_system_error;
mod deliver_table;
mod lookup_found;
mod lookup_refused;
mod relative_cwd_refused;
mod send_agy_from_name;
mod send_delivered;
mod send_from_name;
mod send_refused;
mod serve_wire;
mod closed_subscription_unsubscribes;
mod completed_turn_sends_no_report;
mod failed_delivery_unsubscribes;
mod failed_turn_reports_to_the_sender_thread;
mod holds_nested_hold_keeps_thread;
mod holds_release_unheld_thread;
mod queued_delivery_unsubscribes_at_once;
mod watch_closed_subscription_ends_wait;
mod watch_completed_turn_silent;
mod watch_event_after_wait;
mod watch_event_before_wait;
mod watch_event_other_turn_ignored;
mod watch_missing_kind_generic;
mod watch_other_kind_named;
mod watch_rate_limit_reported;
mod watch_reset_unavailable;
mod watch_usage_limit_reported;
mod watched_turn_keeps_its_thread_subscribed;

use std::collections::{HashMap, VecDeque};
use std::time::Duration;
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use serde_json::{Value, json};

use super::Bridge;
use crate::identity::CallerEnvironment;
use crate::process::Ancestor;
use crate::protocol::Candidate;
use crate::transport::claude::SessionFile;
use crate::transport::codex::jsonrpc::RpcError;
use crate::transport::codex::{CallError, CodexApi, TurnCompletedWaiter, TurnStartedWaiter};

pub(super) const NAMING_WAIT: Duration = Duration::from_millis(300);
pub(super) const MESSAGE_ID: &str = "5b0f0a52-6c1c-4c8e-9a52-1d6e0d2f1f10";
pub(super) const CALLER_SESSION: &str = "caller-session";
pub(super) const CALLER_PID: u32 = 50;
pub(super) const CALLER_CONFIG_DIR: &str = "C:/cfg-caller";

enum FakeTurn {
    Waiting(tokio::sync::oneshot::Sender<Value>),
    Ended(Value),
}

#[derive(Default)]
pub(super) struct FakeCodex {
    script: Mutex<HashMap<String, VecDeque<Result<Value, CallError>>>>,
    calls: Mutex<Vec<(String, Value)>>,
    started: Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>,
    hold_turn_started: std::sync::atomic::AtomicBool,
    turns: Mutex<HashMap<String, FakeTurn>>,
    closed: std::sync::atomic::AtomicBool,
}

impl FakeCodex {
    pub fn on(&self, method: &str, result: Result<Value, CallError>) -> &Self {
        self.script.lock().unwrap().entry(method.to_string()).or_default().push_back(result);
        self
    }

    /// Delivers a `turn/completed` notification, kept for a waiter that has not asked yet.
    pub fn finish_turn(&self, turn_id: &str, turn: Value) {
        let mut turns = self.turns.lock().unwrap();
        match turns.remove(turn_id) {
            Some(FakeTurn::Waiting(tx)) => {
                let _ = tx.send(turn);
            }
            _ => {
                turns.insert(turn_id.to_string(), FakeTurn::Ended(turn));
            }
        }
    }

    /// The connection closes: pending waiters end without a turn, and new expectations fail.
    pub fn close(&self) {
        self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        self.turns.lock().unwrap().clear();
    }

    pub fn hold_turn_started(&self) -> &Self {
        self.hold_turn_started.store(true, std::sync::atomic::Ordering::SeqCst);
        self
    }

    pub fn announce_turn_started(&self, thread_id: &str) {
        if let Some(tx) = self.started.lock().unwrap().remove(thread_id) {
            let _ = tx.send(());
        }
    }

    pub fn calls(&self) -> Vec<(String, Value)> {
        self.calls.lock().unwrap().clone()
    }

    pub fn methods(&self) -> Vec<String> {
        self.calls().into_iter().map(|(method, _)| method).collect()
    }

    pub fn params_of(&self, method: &str) -> Vec<Value> {
        self.calls().into_iter().filter(|(m, _)| m == method).map(|(_, params)| params).collect()
    }
}

#[async_trait::async_trait]
impl CodexApi for FakeCodex {
    async fn call(&self, method: &str, params: Value) -> Result<Value, CallError> {
        self.calls.lock().unwrap().push((method.to_string(), params));
        let scripted = self.script.lock().unwrap().get_mut(method).and_then(VecDeque::pop_front);
        if method == "turn/start" && scripted.as_ref().is_some_and(Result::is_ok) && !self.hold_turn_started.load(std::sync::atomic::Ordering::SeqCst) {
            let thread_id = self.calls.lock().unwrap().last().and_then(|(_, p)| p["threadId"].as_str().map(str::to_string));
            if let Some(thread_id) = thread_id {
                self.announce_turn_started(&thread_id);
            }
        }
        scripted.unwrap_or_else(|| Err(CallError::Rejected(RpcError { code: None, message: format!("unscripted call {method}"), data: None })))
    }

    async fn expect_turn_completed(&self, turn_id: &str) -> Result<TurnCompletedWaiter, CallError> {
        if self.closed.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(CallError::NotSent("the codex connection that holds the thread subscription is gone".to_string()));
        }
        let (tx, rx) = tokio::sync::oneshot::channel();
        let mut turns = self.turns.lock().unwrap();
        match turns.remove(turn_id) {
            Some(FakeTurn::Ended(turn)) => {
                let _ = tx.send(turn);
            }
            _ => {
                turns.insert(turn_id.to_string(), FakeTurn::Waiting(tx));
            }
        }
        Ok(TurnCompletedWaiter(rx))
    }

    async fn expect_turn_started(&self, thread_id: &str) -> Result<TurnStartedWaiter, CallError> {
        self.calls.lock().unwrap().push(("expect_turn_started".to_string(), json!({"threadId": thread_id})));
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.started.lock().unwrap().insert(thread_id.to_string(), tx);
        Ok(TurnStartedWaiter(rx))
    }
}

pub(super) fn not_steerable() -> CallError {
    CallError::Rejected(RpcError {
        code: Some(-32600),
        message: "cannot steer a review turn".to_string(),
        data: Some(json!({"codexErrorInfo": {"activeTurnNotSteerable": {"turnKind": "review"}}})),
    })
}

pub(super) fn rejected(message: &str) -> CallError {
    CallError::Rejected(RpcError { code: Some(-32600), message: message.to_string(), data: None })
}

pub(super) fn lost(reason: &str) -> CallError {
    CallError::Lost(reason.to_string())
}

pub(super) fn resumed(status: Value, newest_turns: Value) -> Value {
    json!({"thread": {"id": "t1", "status": status, "turns": []}, "initialTurnsPage": {"data": newest_turns}})
}

pub(super) fn idle() -> Value {
    resumed(json!({"type": "idle"}), json!([]))
}

pub(super) fn active(turn_id: &str) -> Value {
    resumed(json!({"type": "active", "activeFlags": []}), json!([{"id": turn_id, "status": "inProgress", "items": []}]))
}

pub(super) fn listed(threads: &[(&str, Option<&str>, &str)]) -> Value {
    let data: Vec<Value> = threads
        .iter()
        .map(|(id, name, cwd)| match name {
            Some(name) => json!({"id": id, "name": name, "cwd": cwd}),
            None => json!({"id": id, "cwd": cwd}),
        })
        .collect();
    json!({"data": data, "nextCursor": null})
}

pub(super) struct ClaudeCallerEnvironment;

impl CallerEnvironment for ClaudeCallerEnvironment {
    fn ancestry(&self, _pid: u32) -> Result<Vec<Ancestor>> {
        Ok(vec![Ancestor { pid: 1, start: 10 }, Ancestor { pid: CALLER_PID, start: 500 }])
    }

    fn claude_session(&self, pid: u32, config_dir: &str) -> Result<Option<SessionFile>> {
        Ok((pid == CALLER_PID && config_dir == CALLER_CONFIG_DIR).then(|| SessionFile {
            pid,
            session_id: CALLER_SESSION.to_string(),
            proc_start: 500,
            pid_domain: "win32:test".to_string(),
            messaging_socket_path: String::new(),
            name: None,
        }))
    }

    fn codex_daemon(&self) -> Result<Ancestor> {
        bail!("no daemon in this environment")
    }

    fn agy_process(&self, _conversation_id: &str) -> Result<Ancestor> {
        bail!("no agy process in this environment")
    }

    fn agy_title(&self, _conversation_id: &str) -> Result<Option<String>> {
        bail!("no agy title in this environment")
    }
}

pub(super) struct CodexCallerEnvironment;

impl CallerEnvironment for CodexCallerEnvironment {
    fn ancestry(&self, _pid: u32) -> Result<Vec<Ancestor>> {
        Ok(vec![Ancestor { pid: 1, start: 10 }, Ancestor { pid: 60, start: 600 }])
    }

    fn claude_session(&self, _pid: u32, _config_dir: &str) -> Result<Option<SessionFile>> {
        Ok(None)
    }

    fn codex_daemon(&self) -> Result<Ancestor> {
        Ok(Ancestor { pid: 60, start: 600 })
    }

    fn agy_process(&self, _conversation_id: &str) -> Result<Ancestor> {
        bail!("no agy process in this environment")
    }

    fn agy_title(&self, _conversation_id: &str) -> Result<Option<String>> {
        bail!("no agy title in this environment")
    }
}

pub(super) fn claude_caller() -> Vec<Candidate> {
    vec![Candidate::Claude { pid: CALLER_PID, session_id: CALLER_SESSION.to_string(), config_dir: CALLER_CONFIG_DIR.to_string() }]
}

pub(super) fn bridge(codex: &Arc<FakeCodex>, env: Arc<dyn CallerEnvironment>) -> Arc<Bridge> {
    Arc::new(Bridge::new(codex.clone(), env, std::env::temp_dir().join("relay-test-no-agy"), crate::routes::Routes::new(rusqlite::Connection::open_in_memory().unwrap()).unwrap()))
}

pub(super) fn bridge_for_claude_caller(codex: &Arc<FakeCodex>) -> Arc<Bridge> {
    bridge(codex, Arc::new(ClaudeCallerEnvironment))
}
