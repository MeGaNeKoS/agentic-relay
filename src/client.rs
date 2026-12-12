use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Subcommand;
use uuid::Uuid;

use crate::local_endpoint;
use crate::protocol::{Candidate, DeliveryMode, Request, Response, Target};
use crate::transport::codex::jsonrpc::CALL_TIMEOUT;

// The longest fixed chain of daemon waits a send can make: connect (one call wait plus 30s), seven calls,
// and the 30s turn-started wait. Pagination of by-name lookups is not bounded here.
const RESPONSE_TIMEOUT: Duration = CALL_TIMEOUT
    .saturating_mul(8)
    .saturating_add(Duration::from_secs(60));

const CLAUDE_FORM: &str = "relay send claude <session id> <message>";
const CODEX_FORMS: &str =
    "relay send codex <thread id> <message>\n       relay send codex <name> <cwd> <message>";
const AGY_FORM: &str = "relay send agy <conversation id or title> <message>";
pub const SEND_FORMS: &str = "relay send claude <session id> <message>\n       relay send codex <thread id> <message>\n       relay send codex <name> <cwd> <message>\n       relay send --steer codex <thread id> <message>\n       relay send codex --steer <thread id> <message>\n       relay send --queue codex <thread id> <message>\n       relay send codex --queue <thread id> <message>\n       relay send agy <conversation id or title> <message>";

#[derive(Subcommand)]
pub enum SendTarget {
    /// Sends to a Claude Code session by its session id.
    #[command(override_usage = CLAUDE_FORM)]
    Claude {
        #[arg(value_name = "session id")]
        session_id: String,
        #[arg(allow_hyphen_values = true)]
        message: String,
    },
    /// Sends to a Codex thread by its id, or to the thread with a name in a working directory.
    #[command(override_usage = CODEX_FORMS)]
    Codex {
        /// A thread id, or a thread name when a cwd and a message follow.
        #[arg(value_name = "thread id or name")]
        id_or_name: String,
        /// The message, or with a name the absolute working directory.
        #[arg(value_name = "message or cwd", allow_hyphen_values = true)]
        message_or_cwd: String,
        /// The message, when the target is a name and a cwd.
        #[arg(value_name = "message", allow_hyphen_values = true)]
        message: Option<String>,
    },
    /// Sends to an agy session by its conversation id or title.
    #[command(override_usage = AGY_FORM)]
    Agy {
        #[arg(value_name = "conversation id or title")]
        id_or_title: String,
        #[arg(allow_hyphen_values = true)]
        message: String,
    },
}

pub fn resolve_target(target: SendTarget, config_dir: &str) -> Result<(Target, String)> {
    match target {
        SendTarget::Claude {
            session_id,
            message,
        } => Ok((
            Target::Claude {
                session_id,
                config_dir: config_dir.into(),
            },
            message,
        )),
        SendTarget::Codex {
            id_or_name,
            message_or_cwd,
            message: None,
        } => Ok((
            Target::CodexId {
                thread_id: id_or_name,
            },
            message_or_cwd,
        )),
        SendTarget::Codex { id_or_name, .. } if Uuid::parse_str(&id_or_name).is_ok() => {
            bail!(
                "`relay send codex <thread id>` takes one message argument but got extra arguments; quote the whole message as one argument\nusage: {CODEX_FORMS}"
            )
        }
        SendTarget::Codex {
            id_or_name,
            message_or_cwd,
            message: Some(message),
        } => Ok((
            Target::CodexName {
                name: id_or_name,
                cwd: message_or_cwd,
            },
            message,
        )),
        SendTarget::Agy {
            id_or_title,
            message,
        } => Ok((Target::Agy { id_or_title }, message)),
    }
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

pub fn collect_candidates(
    claude_pid: Option<String>,
    claude_session: Option<String>,
    claude_config_dir: &str,
    codex_thread: Option<String>,
    agy_conversation: Option<String>,
) -> Result<Vec<Candidate>> {
    let mut candidates = Vec::new();
    match (claude_pid, claude_session) {
        (Some(pid), Some(session_id)) => {
            let pid = pid
                .parse()
                .context("CLAUDE_PID is not a valid process id")?;
            candidates.push(Candidate::Claude {
                pid,
                session_id,
                config_dir: claude_config_dir.into(),
            });
        }
        (None, None) => {}
        _ => bail!("CLAUDE_PID and CLAUDE_CODE_SESSION_ID must be set together"),
    }
    if let Some(thread_id) = codex_thread {
        candidates.push(Candidate::Codex { thread_id });
    }
    if let Some(conversation_id) = agy_conversation {
        candidates.push(Candidate::Agy { conversation_id });
    }
    if candidates.is_empty() {
        bail!(
            "no caller identity: run this from inside a Claude Code session, a Codex thread, or an agy session"
        );
    }
    Ok(candidates)
}

pub fn candidates_from_env(config_dir: &str) -> Result<Vec<Candidate>> {
    let pid = non_empty_env("CLAUDE_PID");
    let session_dir = match pid.as_deref().and_then(|p| p.parse().ok()) {
        Some(pid) => crate::transport::claude::config_dir_of_pid(pid, config_dir)?,
        None => config_dir.to_string(),
    };
    collect_candidates(
        pid,
        non_empty_env("CLAUDE_CODE_SESSION_ID"),
        &session_dir,
        non_empty_env("CODEX_THREAD_ID"),
        non_empty_env("ANTIGRAVITY_CONVERSATION_ID"),
    )
}

fn render(response: &Response) -> (String, ExitCode) {
    match response {
        Response::Delivered {
            message_id,
            note: None,
        } => (format!("delivered {message_id}"), ExitCode::SUCCESS),
        Response::Delivered {
            message_id,
            note: Some(note),
        } => (
            format!("delivered {message_id}\nnote: {note}"),
            ExitCode::SUCCESS,
        ),
        Response::Accepted { message_id } => (
            format!("failed: unexpected accepted answer for message id {message_id}"),
            ExitCode::from(1),
        ),
        Response::Failed { reason, .. } => (format!("failed: {reason}"), ExitCode::from(1)),
        Response::MayNotHaveLanded { message_id, reason } => (
            format!("may not have landed (message id {message_id}): {reason}"),
            ExitCode::from(2),
        ),
    }
}

async fn exchange(request: &Request) -> Result<Option<Response>> {
    let conn = local_endpoint::connect().await?;
    if local_endpoint::write_json_line(&conn, &serde_json::to_string(request)?)
        .await
        .is_err()
    {
        return Ok(None);
    }
    let Ok(Some(line)) = local_endpoint::read_json_line(&conn, RESPONSE_TIMEOUT).await else {
        return Ok(None);
    };
    Ok(serde_json::from_str(&line).ok())
}

fn validate_delivery_mode(target: &Target, mode: DeliveryMode) -> Result<()> {
    if mode != DeliveryMode::Default
        && !matches!(target, Target::CodexId { .. } | Target::CodexName { .. })
    {
        bail!("--steer and --queue require a Codex destination");
    }
    Ok(())
}

pub async fn run_ask(send: SendTarget, wait: u16, mode: DeliveryMode) -> Result<ExitCode> {
    let config_dir = crate::transport::claude::config_dir_from_env()?;
    let (target, text) = resolve_target(send, &config_dir)?;
    validate_delivery_mode(&target, mode)?;
    let caller_candidates = candidates_from_env(&config_dir)?;
    let request = if mode == DeliveryMode::Default {
        Request::Ask {
            caller_candidates,
            target,
            text,
            wait,
        }
    } else {
        Request::AskWithMode {
            caller_candidates,
            target,
            text,
            wait,
            mode,
        }
    };
    let conn = local_endpoint::connect().await?;
    let line = serde_json::to_string(&request)?;
    if local_endpoint::write_json_line(&conn, &line).await.is_err() {
        eprintln!("may not have landed: connection lost during send");
        return Ok(ExitCode::from(2));
    }
    let Ok(Some(line)) = local_endpoint::read_json_line(&conn, RESPONSE_TIMEOUT).await else {
        eprintln!("may not have landed: missing delivery receipt");
        return Ok(ExitCode::from(2));
    };
    let response: Response = serde_json::from_str(&line)?;
    let (receipt, code) = render(&response);
    if !matches!(response, Response::Delivered { .. }) {
        eprintln!("{receipt}");
        return Ok(code);
    }
    println!("{receipt}");
    local_endpoint::write_json_line(&conn, crate::protocol::READY).await?;
    let deadline = Duration::from_secs(wait.into()) + local_endpoint::REQUEST_READ_TIMEOUT;
    let answer = local_endpoint::read_json_line(&conn, deadline)
        .await?
        .context("reply connection closed after delivery")?;
    match serde_json::from_str::<Option<String>>(&answer)? {
        Some(frame) => {
            println!("{frame}");
            Ok(ExitCode::SUCCESS)
        }
        None => {
            eprintln!("no reply within {wait}s, late replies follow the normal route");
            Ok(ExitCode::from(3))
        }
    }
}

pub async fn run_send(send: SendTarget, mode: DeliveryMode) -> Result<ExitCode> {
    let config_dir = crate::transport::claude::config_dir_from_env()?;
    let (target, text) = resolve_target(send, &config_dir)?;
    validate_delivery_mode(&target, mode)?;
    let caller_candidates = candidates_from_env(&config_dir)?;
    let message_id = Uuid::new_v4().to_string();
    let request = if mode == DeliveryMode::Default {
        Request::Send {
            message_id: message_id.clone(),
            caller_candidates,
            target,
            text,
        }
    } else {
        Request::SendWithMode {
            message_id: message_id.clone(),
            caller_candidates,
            target,
            text,
            mode,
        }
    };

    submit(request, message_id).await
}

pub async fn run_reply(in_reply_to: String, text: String, mode: DeliveryMode) -> Result<ExitCode> {
    let config_dir = crate::transport::claude::config_dir_from_env()?;
    let caller_candidates = candidates_from_env(&config_dir)?;
    let message_id = Uuid::new_v4().to_string();
    let request = if mode == DeliveryMode::Default {
        Request::Reply {
            message_id: message_id.clone(),
            caller_candidates,
            text,
            in_reply_to,
            background: false,
        }
    } else {
        Request::ReplyWithMode {
            message_id: message_id.clone(),
            caller_candidates,
            text,
            in_reply_to,
            background: false,
            mode,
        }
    };
    submit(request, message_id).await
}

async fn submit(request: Request, message_id: String) -> Result<ExitCode> {
    let response = exchange(&request)
        .await?
        .unwrap_or_else(|| Response::MayNotHaveLanded {
            message_id,
            reason: "the relay server's answer never arrived".to_string(),
        });
    let (line, code) = render(&response);
    if matches!(response, Response::Delivered { .. }) {
        println!("{line}");
    } else {
        eprintln!("{line}");
    }
    Ok(code)
}

pub async fn send_reply(
    caller_candidates: Vec<Candidate>,
    text: String,
    in_reply_to: String,
) -> Result<Response> {
    let request = Request::Reply {
        message_id: Uuid::new_v4().to_string(),
        caller_candidates,
        text,
        in_reply_to,
        background: true,
    };
    exchange(&request)
        .await?
        .context("no response received from relay bridge")
}

#[cfg(test)]
#[path = "tests/client/mod.rs"]
mod tests;
