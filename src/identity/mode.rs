use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// How a sender gets its tool calls approved, in the two classes Claude Code's `from-mode` attribute knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Bypass,
    Prompting,
}

impl Mode {
    pub fn attr(self) -> &'static str {
        match self {
            Self::Bypass => "bypass",
            Self::Prompting => "prompting",
        }
    }
}

const CHUNK: usize = 256 * 1024;
const MAX_SCAN: u64 = 32 * 1024 * 1024;

pub fn claude_mode(value: &str) -> Option<Mode> {
    match value {
        "bypassPermissions" => Some(Mode::Bypass),
        "default" | "acceptEdits" | "auto" | "dontAsk" => Some(Mode::Prompting),
        _ => None,
    }
}

pub fn agy_mode(value: &str) -> Option<Mode> {
    match value {
        "always-proceed" => Some(Mode::Bypass),
        "request-review" | "strict" => Some(Mode::Prompting),
        _ => None,
    }
}

/// The transcript is `<config dir>/projects/<project slug>/<session id>.jsonl`.
pub fn find_transcript(config_dir: &Path, session_id: &str) -> Option<PathBuf> {
    let file = format!("{session_id}.jsonl");
    std::fs::read_dir(config_dir.join("projects"))
        .ok()?
        .flatten()
        .map(|project| project.path().join(&file))
        .find(|candidate| candidate.is_file())
}

/// The permission mode value of the session's latest `permission-mode` record or user entry, whichever is later in the file.
pub fn latest_mode_value(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let floor = len.saturating_sub(MAX_SCAN);
    let mut pos = len;
    let mut carry: Vec<u8> = Vec::new();
    while pos > floor {
        let size = (CHUNK as u64).min(pos - floor);
        pos -= size;
        file.seek(SeekFrom::Start(pos)).ok()?;
        let mut buf = vec![0; size as usize];
        file.read_exact(&mut buf).ok()?;
        buf.extend_from_slice(&carry);
        let mut end = buf.len();
        while let Some(newline) = buf[..end].iter().rposition(|&b| b == b'\n') {
            if let Some(value) = mode_in_line(&buf[newline + 1..end]) {
                return Some(value);
            }
            end = newline;
        }
        carry = buf[..end].to_vec();
    }
    if floor == 0 { mode_in_line(&carry) } else { None }
}

fn mode_in_line(line: &[u8]) -> Option<String> {
    const KEY: &[u8] = b"\"permissionMode\"";
    if !line.windows(KEY.len()).any(|w| w == KEY) {
        return None;
    }
    let record: serde_json::Value = serde_json::from_slice(line).ok()?;
    match record.get("type")?.as_str()? {
        "permission-mode" | "user" => record.get("permissionMode")?.as_str().map(str::to_string),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/identity/mode/mod.rs"]
mod tests;
