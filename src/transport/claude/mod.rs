mod discover;
mod pipe;
mod session;

pub use discover::config_dir_of_pid;
pub use session::{SessionFile, config_dir_from_env, read_session, sessions_dir};

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::outcome::Outcome;
use crate::process;

#[derive(Debug, Deserialize)]
struct PeerKey {
    #[serde(rename = "peerToken")]
    peer_token: String,
    #[serde(rename = "procStartFt")]
    proc_start_ft: String,
    #[serde(rename = "pidDomain")]
    pid_domain: String,
}

fn key_hash(messaging_socket_path: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(messaging_socket_path.to_lowercase().as_bytes());
    hex::encode(hasher.finalize())
}

fn read_peer_key(dir: &Path, session: &SessionFile) -> Result<PeerKey> {
    let path = dir.join(format!("{}.{}.key", session.pid, key_hash(&session.messaging_socket_path)));
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))
}

#[derive(Serialize)]
struct AuthFrame<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    token: &'a str,
}

#[derive(Serialize)]
struct UserFrame<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    message: UserMessage<'a>,
}

#[derive(Serialize)]
struct UserMessage<'a> {
    role: &'static str,
    content: &'a str,
}

fn live_sessions(
    files: Vec<SessionFile>,
    session_id: &str,
    start_time: impl Fn(u32) -> Result<Option<u64>>,
) -> Result<Vec<SessionFile>> {
    let mut live = Vec::new();
    for file in files.into_iter().filter(|f| f.session_id == session_id) {
        if start_time(file.pid)? == Some(file.proc_start) {
            live.push(file);
        }
    }
    Ok(live)
}

pub fn locate(hint: &str, session_id: &str) -> Result<(String, SessionFile)> {
    let dirs = discover::config_dirs(hint, &discover::listed_dirs()?);
    let dir = discover::dir_holding_session(&dirs, session_id, process::start_time).unwrap_or_else(|| hint.to_string());
    let session = select_live(&sessions_dir(&dir), session_id, process::start_time)?;
    Ok((dir, session))
}

pub async fn deliver_exact(config_dir: &str, session_id: &str, expected: process::Ancestor, frame: &str) -> Result<Outcome> {
    let dir = sessions_dir(config_dir);
    let session = read_session(&dir, expected.pid)?.context("original Claude session is no longer available")?;
    anyhow::ensure!(
        session.pid == expected.pid && session.session_id == session_id && session.proc_start == expected.start
            && process::start_time(expected.pid)? == Some(expected.start),
        "original Claude session has changed"
    );
    write_session(&dir, &session, frame).await
}

#[cfg(test)]
async fn deliver_with(
    sessions_dir: &Path,
    session_id: &str,
    frame: &str,
    start_time: impl Fn(u32) -> Result<Option<u64>>,
) -> Outcome {
    let outcome = match select_live(sessions_dir, session_id, start_time) {
        Ok(session) => write_session(sessions_dir, &session, frame).await,
        Err(e) => Err(e),
    };
    outcome.unwrap_or_else(|e| Outcome::failed(format!("{e:#}")))
}

fn select_live(sessions_dir: &Path, session_id: &str, start_time: impl Fn(u32) -> Result<Option<u64>>) -> Result<SessionFile> {
    let files = session::list_sessions(sessions_dir)?;
    let mut live = live_sessions(files, session_id, start_time)?;
    let session = match live.len() {
        0 => anyhow::bail!("not reachable: no live Claude Code session with id {session_id}"),
        1 => live.remove(0),
        _ => {
            let pids: Vec<String> = live.iter().map(|s| s.pid.to_string()).collect();
            anyhow::bail!(
                "ambiguous: Claude Code session {session_id} has live session files for pids {}",
                pids.join(", ")
            );
        }
    };

    Ok(session)
}

async fn write_session(sessions_dir: &Path, session: &SessionFile, frame: &str) -> Result<Outcome> {
    let key = read_peer_key(sessions_dir, session)?;
    if key.proc_start_ft != session.proc_start.to_string() || key.pid_domain != session.pid_domain {
        return Ok(Outcome::failed(format!("the peer key for pid {} does not match its session file", session.pid)));
    }

    let auth = serde_json::to_string(&AuthFrame { kind: "auth", token: &key.peer_token })?;
    let user = serde_json::to_string(&UserFrame { kind: "user", message: UserMessage { role: "user", content: frame } })?;
    Ok(pipe::write_lines(&session.messaging_socket_path, &[auth, user]).await)
}

#[cfg(test)]
#[path = "../../tests/transport/claude/mod.rs"]
mod tests;
