use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use uuid::Uuid;

use super::{Bridge, codex_create, codex_deliver, codex_resolve, codex_watch};
use crate::frame;
use crate::routes::Endpoint;
use crate::identity::{Caller, Identity, Refusal, resolve_routed};
use crate::outcome::Outcome;
use crate::protocol::{Candidate, Target};
use crate::transport::agy;
use crate::transport::claude;
use crate::transport::codex::TurnCompletedWaiter;
use crate::transport::norm_cwd;

const SELF_SEND: &str = "refusing to send to yourself";
const TURN_STARTED_TIMEOUT: Duration = Duration::from_secs(30);

fn reply_target(sender: &Identity) -> Target {
    match sender {
        Identity::Claude { session_id, config_dir } => Target::Claude { session_id: session_id.clone(), config_dir: config_dir.clone() },
        Identity::Codex { thread_id } => Target::CodexId { thread_id: thread_id.clone() },
        Identity::Agy { conversation_id } => Target::Agy { id_or_title: conversation_id.clone() },
    }
}

fn validate(message_id: &str, text: &str) -> Result<(), Outcome> {
    if Uuid::parse_str(message_id).is_err() {
        return Err(Outcome::failed("message_id must be a UUID"));
    }
    if text.is_empty() {
        return Err(Outcome::failed("the message is empty"));
    }
    Ok(())
}

impl Bridge {
    pub async fn send(self: &Arc<Self>, cli_pid: u32, message_id: &str, candidates: &[Candidate], target: &Target, text: &str) -> Outcome {
        let mut caller = None;
        let outcome = self.send_as(&mut caller, cli_pid, message_id, candidates, target, text).await;
        let caller = caller.map_or_else(|| "unidentified".to_string(), |c| c.address());
        tracing::info!("send {message_id} from {caller} (pid {cli_pid}) to {target:?}: {outcome:?}");
        outcome
    }

    async fn send_as(
        self: &Arc<Self>,
        caller: &mut Option<Identity>,
        cli_pid: u32,
        message_id: &str,
        candidates: &[Candidate],
        target: &Target,
        text: &str,
    ) -> Outcome {
        if let Err(outcome) = validate(message_id, text) {
            return outcome;
        }
        let (resolved, process) = match resolve_routed(candidates, cli_pid, &*self.env, &*self.codex).await {
            Ok(resolved) => resolved,
            Err(Refusal(reason)) => return Outcome::failed(reason),
        };
        *caller = Some(resolved.identity.clone());
        let frame = frame::render_for(target, message_id, None, &resolved, text);
        let sender = Endpoint::new(resolved.identity, process);
        if let Target::CodexName { name, cwd } = target {
            return self.send_by_name(&sender, name, cwd, message_id, &frame).await;
        }
        let recipient = match self.locate(&sender.identity, target) {
            Ok(recipient) => recipient,
            Err(e) => return Outcome::failed(format!("{e:#}")),
        };
        self.dispatch(&sender, &recipient, message_id, &frame, None).await
    }

    fn locate(&self, sender: &Identity, target: &Target) -> anyhow::Result<Endpoint> {
        let identity = match target {
            Target::Claude { session_id, config_dir } => {
                if matches!(sender, Identity::Claude { session_id: own, .. } if own == session_id) {
                    anyhow::bail!(SELF_SEND);
                }
                let (config_dir, session) = claude::locate(config_dir, session_id)?;
                let process = crate::process::Ancestor { pid: session.pid, start: session.proc_start };
                return Ok(Endpoint::new(Identity::Claude { session_id: session.session_id, config_dir }, Some(process)));
            }
            Target::CodexId { thread_id } => Identity::Codex { thread_id: thread_id.clone() },
            Target::Agy { id_or_title } => {
                let conversation_id = agy::resolve_target(&agy::summaries_db_path(&self.agy_dir), id_or_title)?;
                Identity::Agy { conversation_id }
            }
            Target::CodexName { .. } => anyhow::bail!("a named Codex thread requires name lookup"),
        };
        Ok(Endpoint::new(identity, None))
    }

    pub async fn reply(
        self: &Arc<Self>,
        cli_pid: u32,
        message_id: &str,
        candidates: &[Candidate],
        text: &str,
        in_reply_to: &str,
        background: bool,
    ) -> Result<Option<Outcome>, Outcome> {
        validate(message_id, text)?;
        if Uuid::parse_str(in_reply_to).is_err() {
            return Err(Outcome::failed("in_reply_to must be a UUID"));
        }
        let (caller, process) = resolve_routed(candidates, cli_pid, &*self.env, &*self.codex)
            .await.map_err(|Refusal(reason)| Outcome::failed(reason))?;
        let sender = Endpoint::new(caller.identity.clone(), process);
        let target = self.routes.sender(in_reply_to, &sender).map_err(|e| Outcome::failed(format!("{e:#}")))?;
        let frame = frame::render_for(&reply_target(&target.identity), message_id, Some(in_reply_to), &caller, text);
        if !background {
            return Ok(Some(self.dispatch(&sender, &target, message_id, &frame, Some(in_reply_to)).await));
        }
        let bridge = Arc::clone(self);
        let message_id = message_id.to_string();
        let in_reply_to = in_reply_to.to_string();
        tokio::spawn(async move {
            let outcome = bridge.dispatch(&sender, &target, &message_id, &frame, Some(&in_reply_to)).await;
            tracing::info!("reply {message_id} to {in_reply_to}: {outcome:?}");
        });
        Ok(None)
    }

    async fn dispatch(self: &Arc<Self>, sender: &Endpoint, recipient: &Endpoint, id: &str, frame: &str, reply_to: Option<&str>) -> Outcome {
        if sender.matches(recipient) {
            return Outcome::failed(SELF_SEND);
        }
        let _target = self.locks.acquire(recipient.identity.address()).await;
        if let (Identity::Agy { conversation_id }, Some(original)) = (&recipient.identity, reply_to) {
            match agy::answered_before(&self.agy_dir, conversation_id, original) {
                Ok(true) => return Outcome::Delivered { note: Some(format!("a reply to {original} is already in the conversation")) },
                Ok(false) => {}
                Err(e) => return Outcome::failed(format!("{e:#}")),
            }
        }
        if let Err(e) = self.routes.record(id, sender, recipient) {
            return Outcome::failed(format!("{e:#}"));
        }
        if let Some(original) = reply_to && let Some(outcome) = self.replies.deliver(original, frame).await {
            return outcome;
        }
        let outcome = match &recipient.identity {
            Identity::Claude { session_id, config_dir } => match recipient.claude_process() {
                Ok(process) => claude::deliver_exact(config_dir, session_id, process, frame).await.unwrap_or_else(|e| Outcome::failed(format!("{e:#}"))),
                Err(e) => Outcome::failed(e.to_string()),
            },
            Identity::Codex { thread_id } => {
                let delivery = codex_deliver::deliver(&*self.codex, thread_id, id, frame).await;
                self.settle_thread(&sender.identity, thread_id, id, delivery.turn_id.filter(|_| reply_to.is_none())).await;
                delivery.outcome
            }
            Identity::Agy { conversation_id } => agy::deliver(&self.agy_dir, conversation_id, frame).await,
        };
        self.finish_delivery(id, outcome)
    }

    fn finish_delivery(&self, id: &str, outcome: Outcome) -> Outcome {
        if matches!(outcome, Outcome::Failed(_)) && let Err(e) = self.routes.forget(id) {
            tracing::error!("removing undelivered route {id}: {e:#}");
        }
        outcome
    }

    /// The caller holds the thread's lock. A watched turn keeps the thread subscribed until
    /// it completes; any other delivery ends the subscription unless a watched turn still holds it.
    async fn settle_thread(self: &Arc<Self>, sender: &Identity, thread_id: &str, message_id: &str, turn_id: Option<String>) {
        let Some(turn_id) = turn_id else {
            self.unsubscribe_unless_held(thread_id).await;
            return;
        };
        match self.codex.expect_turn_completed(&turn_id).await {
            Ok(completed) => {
                self.holds.hold(thread_id);
                let bridge = Arc::clone(self);
                let sender = sender.clone();
                let thread_id = thread_id.to_string();
                let message_id = message_id.to_string();
                tokio::spawn(async move {
                    bridge.finish_watch(&sender, &thread_id, &message_id, &turn_id, completed).await;
                });
            }
            Err(e) => {
                tracing::warn!("watching turn {turn_id} of thread {thread_id}: {e}");
                self.unsubscribe_unless_held(thread_id).await;
            }
        }
    }

    async fn unsubscribe_unless_held(&self, thread_id: &str) {
        if !self.holds.is_held(thread_id) {
            self.unsubscribe(thread_id).await;
        }
    }

    async fn unsubscribe(&self, thread_id: &str) {
        if let Err(e) = self.codex.call("thread/unsubscribe", json!({"threadId": thread_id})).await {
            tracing::warn!("thread/unsubscribe {thread_id}: {e}");
        }
    }

    /// Boxed so that the spawned watch and the reply it sends, which may deliver into another watched thread, do not form a cycle the compiler cannot prove `Send` through.
    pub(super) fn finish_watch<'a>(
        self: &'a Arc<Self>,
        sender: &'a Identity,
        thread_id: &'a str,
        message_id: &'a str,
        turn_id: &'a str,
        completed: TurnCompletedWaiter,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            let turn = completed.wait().await;
            {
                let _target = self.locks.acquire(format!("codex {thread_id}")).await;
                if self.holds.release(thread_id) {
                    self.unsubscribe(thread_id).await;
                }
            }
            let Some(turn) = turn else {
                tracing::info!("turn {turn_id} of thread {thread_id}: the subscription closed before it completed; nothing reported");
                return;
            };
            let Some(text) = codex_watch::failure_report(&*self.codex, &turn).await else {
                return;
            };
            let report_id = Uuid::new_v4().to_string();
            let target = reply_target(sender);
            let reporter = Caller { identity: Identity::Codex { thread_id: thread_id.to_string() }, name: None, mode: None };
            let frame = frame::render_for(&target, &report_id, Some(message_id), &reporter, &text);
            let origin = Endpoint::new(reporter.identity, None);
            let recipient = match self.routes.sender(message_id, &origin) {
                Ok(recipient) => recipient,
                Err(e) => {
                    tracing::error!("cannot route failure for {message_id}: {e:#}");
                    return;
                }
            };
            let outcome = self.dispatch(&origin, &recipient, &report_id, &frame, Some(message_id)).await;
            tracing::info!("failure report {report_id} for turn {turn_id} to {}: {outcome:?}", sender.address());
        })
    }

    async fn send_by_name(self: &Arc<Self>, sender: &Endpoint, name: &str, cwd: &str, message_id: &str, frame: &str) -> Outcome {
        if !Path::new(cwd).is_absolute() {
            return Outcome::failed(format!("the cwd must be an absolute path, got {cwd:?}"));
        }
        let _name = self.locks.acquire(format!("codex-name:{name}\0{}", norm_cwd(cwd))).await;
        match codex_resolve::lookup(&*self.codex, &self.names, name, cwd).await {
            Err(outcome) => outcome,
            Ok(codex_resolve::Lookup::Found(thread_id)) => self.dispatch(sender, &Endpoint::new(Identity::Codex { thread_id }, None), message_id, frame, None).await,
            Ok(codex_resolve::Lookup::Missing) => {
                let created = codex_create::create_and_deliver(&*self.codex, &self.names, TURN_STARTED_TIMEOUT, name, cwd, (message_id, frame), |id| {
                    self.routes.record(message_id, sender, &Endpoint::new(Identity::Codex { thread_id: id.to_string() }, None))
                }).await;
                if let Some(thread_id) = created.thread_id {
                    let _target = self.locks.acquire(format!("codex {thread_id}")).await;
                    self.settle_thread(&sender.identity, &thread_id, message_id, created.turn_id).await;
                    return self.finish_delivery(message_id, created.outcome);
                }
                created.outcome
            }
        }
    }
}
