use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use tracing::info;

pub const MAX_START_TIME_DIFF_TICKS: u64 = 50_000_000;

const PID_MARKER: &str = "Starting language server process with pid ";
const PORT_MARKER: &str = "Language server listening on random port at ";
const PORT_SUFFIX: &str = " for HTTP";
const STREAM_START_MARKER: &str = "Starting conversation update stream for ";
const STREAM_STOP_MARKER: &str = "Stopping conversation stream";
const SETTINGS_MARKER: &str = "CLI settings initialized";
const TOOL_PERMISSION_KEY: &str = "toolPermission=";
const SELECTION_MARKER: &str = "Propagating selected model override to backend: label=\"";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessLog {
    pub pid: u32,
    pub proc_start: u64,
    pub http_port: u16,
    pub active_conversation_id: Option<String>,
    pub selected_label: Option<String>,
    pub tool_permission: Option<String>,
}

#[cfg(windows)]
pub fn file_creation_time(file: &File) -> Result<u64> {
    use std::os::windows::fs::MetadataExt;
    let meta = file.metadata()?;
    Ok(meta.creation_time())
}

#[cfg(not(windows))]
pub fn file_creation_time(file: &File) -> Result<u64> {
    let meta = file.metadata()?;
    let created = meta
        .created()
        .with_context(|| "file creation timestamp unavailable")?;
    let d = created.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    Ok((d.as_secs() + 11_644_473_600) * 10_000_000 + (d.subsec_nanos() as u64 / 100))
}

/// `Ok(None)` when the log has no pid or port header yet, which is how a log that
/// is still being written looks.
pub fn parse_log_file(path: &Path) -> Result<Option<ProcessLog>> {
    let file = File::open(path).with_context(|| format!("opening log file {}", path.display()))?;
    let proc_start = file_creation_time(&file)?;
    let mut reader = BufReader::new(file);
    let mut pid: Option<u32> = None;
    let mut http_port: Option<u16> = None;
    let mut active_conversation_id: Option<String> = None;
    let mut selected_label: Option<String> = None;
    let mut tool_permission: Option<String> = None;
    let mut buf = Vec::new();
    let mut line_idx = 0usize;

    loop {
        buf.clear();
        let read = reader
            .read_until(b'\n', &mut buf)
            .with_context(|| format!("reading log file {}", path.display()))?;
        if read == 0 {
            break;
        }
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim_end();

        if pid.is_none()
            && line_idx < 10
            && let Some(pos) = line.find(PID_MARKER)
        {
            let rest = &line[pos + PID_MARKER.len()..];
            let pid_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(p) = pid_str.parse::<u32>() {
                pid = Some(p);
            }
        }

        if http_port.is_none()
            && line_idx < 15
            && line.ends_with(PORT_SUFFIX)
            && let Some(pos) = line.find(PORT_MARKER)
        {
            let rest = &line[pos + PORT_MARKER.len()..];
            if let Some(for_http) = rest.find(PORT_SUFFIX) {
                let port_str = rest[..for_http].trim();
                if let Ok(p) = port_str.parse::<u16>() {
                    http_port = Some(p);
                }
            }
        }

        if let Some(pos) = line.find(STREAM_START_MARKER) {
            let rest = &line[pos + STREAM_START_MARKER.len()..];
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            if !id.is_empty() {
                active_conversation_id = Some(id);
            }
        } else if line.contains(STREAM_STOP_MARKER) {
            active_conversation_id = None;
        }

        if let Some(pos) = line.find(SELECTION_MARKER) {
            let rest = &line[pos + SELECTION_MARKER.len()..];
            if let Some(end) = rest.find('"') {
                selected_label = Some(rest[..end].to_string());
            }
        }
        if let Some(pos) = line.find(SETTINGS_MARKER)
            && let Some(key) = line[pos..].find(TOOL_PERMISSION_KEY)
        {
            let rest = &line[pos + key + TOOL_PERMISSION_KEY.len()..];
            let value: String = rest.chars().take_while(|c| !c.is_whitespace() && *c != ',').collect();
            tool_permission = Some(value).filter(|v| !v.is_empty());
        }
        line_idx += 1;
    }

    let (Some(pid), Some(http_port)) = (pid, http_port) else {
        return Ok(None);
    };
    Ok(Some(ProcessLog {
        pid,
        proc_start,
        http_port,
        active_conversation_id,
        selected_label,
        tool_permission,
    }))
}

pub fn list_process_logs(log_dir: &Path) -> Result<Vec<ProcessLog>> {
    if !log_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut logs = Vec::new();
    let entries = std::fs::read_dir(log_dir)
        .with_context(|| format!("listing log dir {}", log_dir.display()))?;

    for entry in entries {
        let path = entry
            .with_context(|| format!("listing log dir {}", log_dir.display()))?
            .path();
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if file_name.starts_with("cli-") && file_name.ends_with(".log") {
            match parse_log_file(&path)? {
                Some(log) => logs.push(log),
                None => info!("skipping log {} with no process header yet", path.display()),
            }
        }
    }
    Ok(logs)
}

pub fn find_live_process_for_conversation(
    log_dir: &Path,
    conversation_id: &str,
    start_time: impl Fn(u32) -> Result<Option<u64>>,
) -> Result<ProcessLog> {
    let logs = list_process_logs(log_dir)?;
    let mut matched = Vec::new();

    for mut log in logs {
        if log.active_conversation_id.as_deref() == Some(conversation_id) {
            match start_time(log.pid) {
                Ok(Some(actual_start)) => {
                    if actual_start.abs_diff(log.proc_start) <= MAX_START_TIME_DIFF_TICKS {
                        log.proc_start = actual_start;
                        matched.push(log);
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    return Err(e).with_context(|| {
                        format!("checking start time for agy process {}", log.pid)
                    });
                }
            }
        }
    }

    match matched.len() {
        0 => bail!("no live agy process found owning conversation {conversation_id}"),
        1 => Ok(matched.remove(0)),
        _ => {
            let pids: Vec<String> = matched.iter().map(|l| l.pid.to_string()).collect();
            bail!(
                "multiple live agy processes own conversation {conversation_id}: pids {}",
                pids.join(", ")
            )
        }
    }
}
