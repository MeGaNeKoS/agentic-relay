use std::process::ExitCode;

use anyhow::Result;

#[cfg(windows)]
use std::ffi::{OsStr, OsString};
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
#[cfg(windows)]
use std::path::Path;
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use anyhow::{Context, anyhow, bail};

#[cfg(windows)]
use crate::frame;
#[cfg(windows)]
use crate::identity::{Caller, CallerEnvironment, Refusal, host_environment, resolve_routed};
#[cfg(windows)]
use crate::protocol::Candidate;
#[cfg(windows)]
use crate::transport::codex::{CodexApi, CodexClient};

#[cfg(windows)]
use crate::transport::agy::log::{find_live_process_for_conversation, parse_log_file};
#[cfg(windows)]
use crate::transport::agy::app_data_dir;

#[cfg(windows)]
const CREATE_TIMEOUT: Duration = Duration::from_secs(60);

/// Identities the new agy session must not inherit from the lead that creates it.
#[cfg(windows)]
const IDENTITY_VARIABLES: [&str; 4] = ["CLAUDE_PID", "CLAUDE_CODE_SESSION_ID", "CODEX_THREAD_ID", "ANTIGRAVITY_CONVERSATION_ID"];

/// agy opens its conversation on the first prompt, not at start, so the brief is that prompt.
/// It is framed as a message from the verified caller, so agy's Stop hook sends the reply back to the caller.
#[cfg(windows)]
pub(crate) async fn opening_prompt(brief: &str, candidates: &[Candidate], pid: u32, env: &dyn CallerEnvironment, codex: &dyn CodexApi) -> Result<(String, crate::routes::Endpoint)> {
    if brief.trim().is_empty() {
        bail!("the brief is empty");
    }
    let (Caller { identity, name, .. }, process) = resolve_routed(candidates, pid, env, codex).await.map_err(|Refusal(reason)| anyhow!(reason))?;
    Ok((frame::render(&uuid::Uuid::new_v4().to_string(), &identity, name.as_deref(), brief), crate::routes::Endpoint::new(identity, process)))
}

#[cfg(windows)]
pub async fn run(brief: &str) -> Result<ExitCode> {
    let config_dir = crate::transport::claude::config_dir_from_env()?;
    let candidates = crate::client::candidates_from_env(&config_dir)?;
    let env = host_environment().map_err(|Refusal(reason)| anyhow!(reason))?;
    let (prompt, sender) = opening_prompt(brief, &candidates, std::process::id(), &env, &*CodexClient::new("relay")).await?;

    let routes = crate::routes::Routes::open()?;
    let message_id = frame::extract_id(&prompt).context("missing opening message ID")?;
    let agy_path = which::which("agy.exe").context("agy.exe not found on PATH")?;
    crate::launcher::check_csrf_flag_supported(&agy_path)?;

    let app_data_dir = app_data_dir()?;
    let log_dir = app_data_dir.join("log");
    let conversations_dir = app_data_dir.join("conversations");
    for dir in [&log_dir, &conversations_dir] {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let log_path = log_dir.join(format!("cli-relay-{}.log", uuid::Uuid::new_v4()));

    let exe = std::env::current_exe().context("resolving the relay executable")?;
    let line = command_line(&[
        exe.as_os_str(),
        OsStr::new("agy"),
        OsStr::new("--log-file"),
        log_path.as_os_str(),
        OsStr::new("-i"),
        OsStr::new(&prompt),
    ]);
    let environment = environment_block(std::env::vars_os());
    let window = crate::process::spawn_in_new_console(&line, &environment)?;

    let id = crate::process::wait_until(&conversations_dir, &window.process, CREATE_TIMEOUT, || {
        ready_conversation(&log_dir, &log_path, crate::process::start_time)
    })
    .with_context(|| format!("agy window (relay pid {}) did not report a conversation", window.pid))?;
    let recipient = crate::routes::Endpoint::new(crate::identity::Identity::Agy { conversation_id: id.clone() }, None);
    routes.record(message_id, &sender, &recipient)?;
    println!("{id}");
    Ok(ExitCode::SUCCESS)
}

#[cfg(not(windows))]
pub async fn run(_brief: &str) -> Result<ExitCode> {
    anyhow::bail!("creating an agy session is not implemented on this platform");
}

/// The conversation of the agy process logging to `log_path`, once relay can deliver to it:
/// the conversation stream is open, the model is selected, and the process is live.
#[cfg(windows)]
pub(crate) fn ready_conversation(log_dir: &Path, log_path: &Path, start_time: impl Fn(u32) -> Result<Option<u64>>) -> Result<Option<String>> {
    if !log_path.exists() {
        return Ok(None);
    }
    let Some(log) = parse_log_file(log_path)? else {
        return Ok(None);
    };
    let (Some(id), Some(_)) = (log.active_conversation_id, log.selected_label) else {
        return Ok(None);
    };
    if uuid::Uuid::parse_str(&id).is_err() {
        return Ok(None);
    }
    find_live_process_for_conversation(log_dir, &id, start_time)?;
    Ok(Some(id))
}

#[cfg(windows)]
pub(crate) fn command_line(args: &[&OsStr]) -> String {
    args.iter().map(|arg| quote(arg)).collect::<Vec<_>>().join(" ")
}

#[cfg(windows)]
fn quote(arg: &OsStr) -> String {
    let text = arg.to_string_lossy();
    if !text.is_empty() && !text.contains([' ', '\t', '"']) {
        return text.into_owned();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0;
    for c in text.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(backslashes));
                out.push(c);
                backslashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(backslashes * 2));
    out.push('"');
    out
}

#[cfg(windows)]
pub(crate) fn environment_block(vars: impl Iterator<Item = (OsString, OsString)>) -> Vec<u16> {
    let mut block = Vec::new();
    for (name, value) in vars {
        if IDENTITY_VARIABLES.iter().any(|identity| name.to_string_lossy().eq_ignore_ascii_case(identity)) {
            continue;
        }
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}

#[cfg(all(test, windows))]
#[path = "tests/agy_create/mod.rs"]
mod tests;
