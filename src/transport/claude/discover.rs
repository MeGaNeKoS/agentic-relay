use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use super::session::{list_sessions, sessions_dir};

const LIST_FILE: &str = "claude-config-dirs.txt";

/// `<platform config dir>/relay/claude-config-dirs.txt`: one absolute Claude config dir per line, `#` starts a comment.
pub fn list_path() -> Result<PathBuf> {
    Ok(dirs::config_dir().context("could not resolve the platform's config directory for the Claude config dir list")?.join("relay").join(LIST_FILE))
}

pub(super) fn parse_list(text: &str) -> Result<Vec<String>> {
    let mut dirs = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if !Path::new(line).is_absolute() {
            bail!("the Claude config dir {line:?} in the config dir list is not an absolute path");
        }
        dirs.push(line.to_string());
    }
    Ok(dirs)
}

pub fn listed_dirs() -> Result<Vec<String>> {
    let path = list_path()?;
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_list(&text).with_context(|| format!("reading {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// The dirs to search: `own` first, then the listed dirs; nothing else is looked at.
pub(super) fn config_dirs(own: &str, listed: &[String]) -> Vec<String> {
    let mut dirs = vec![own.to_string()];
    for dir in listed {
        if !dirs.iter().any(|known| Path::new(known) == Path::new(dir)) {
            dirs.push(dir.clone());
        }
    }
    dirs
}

pub(super) fn dir_with_pid(dirs: &[String], pid: u32) -> Option<String> {
    dirs.iter().find(|dir| sessions_dir(dir).join(format!("{pid}.json")).is_file()).cloned()
}

pub(super) fn dir_holding_session(dirs: &[String], session_id: &str, start_time: impl Fn(u32) -> Result<Option<u64>>) -> Option<String> {
    dirs.iter()
        .find(|dir| {
            let Ok(files) = list_sessions(&sessions_dir(dir)) else { return false };
            files.iter().any(|f| f.session_id == session_id && start_time(f.pid).ok().flatten() == Some(f.proc_start))
        })
        .cloned()
}

/// The config dir holding the session file of `pid`, else `own`.
pub fn config_dir_of_pid(pid: u32, own: &str) -> Result<String> {
    let dirs = config_dirs(own, &listed_dirs()?);
    Ok(dir_with_pid(&dirs, pid).unwrap_or_else(|| own.to_string()))
}
