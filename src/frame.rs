use anyhow::{Result, bail};

use crate::identity::{Caller, Identity};
use crate::protocol::Target;

const OPEN: &str = "<cross-session-message";
const CLOSE: &str = "</cross-session-message>";
const CONFIG_DIR_ATTR: &str = "from-config-dir=";

pub fn render(message_id: &str, sender: &Identity, from_name: Option<&str>, text: &str) -> String {
    render_with(message_id, None, sender, from_name, text)
}

pub fn render_reply(message_id: &str, in_reply_to: &str, sender: &Identity, from_name: Option<&str>, text: &str) -> String {
    render_with(message_id, Some(in_reply_to), sender, from_name, text)
}

/// The first body line of a Claude-bound reply names the message it answers.
const REPLY_ID_PREFIX: &str = "in-reply-to: ";

/// Claude Code accepts only `from`, `from-name` and `from-mode`, in that order, and `from` takes no spaces.
/// The frame is shaped by its receiver: agy and Codex get `render` and `render_reply`.
pub fn render_for(target: &Target, message_id: &str, in_reply_to: Option<&str>, sender: &Caller, text: &str) -> String {
    let name = sender.name.as_deref();
    match (target, in_reply_to) {
        (Target::Claude { .. }, _) => render_strict(in_reply_to, sender, text),
        (_, None) => render(message_id, &sender.identity, name, text),
        (_, Some(in_reply_to)) => render_reply(message_id, in_reply_to, &sender.identity, name, text),
    }
}

fn from_label(sender: &Identity) -> String {
    let (kind, id) = sender.kind_and_id();
    let mut label = format!("{kind}:");
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || b"%:_/.-".contains(&byte) {
            label.push(byte as char);
        } else {
            label.push_str(&format!("%{byte:02X}"));
        }
    }
    label
}

fn render_strict(in_reply_to: Option<&str>, sender: &Caller, text: &str) -> String {
    let from_name = sender.name.as_deref().map(|name| format!(" from-name=\"{name}\"")).unwrap_or_default();
    let from_mode = sender.mode.map(|mode| format!(" from-mode=\"{}\"", mode.attr())).unwrap_or_default();
    let body = match in_reply_to {
        Some(id) => format!("{REPLY_ID_PREFIX}{id}\n{text}"),
        None => text.to_string(),
    };
    format!("{OPEN} from=\"{}\"{from_name}{from_mode}>\n{body}\n{CLOSE}", from_label(&sender.identity))
}

fn render_with(message_id: &str, in_reply_to: Option<&str>, sender: &Identity, from_name: Option<&str>, text: &str) -> String {
    let in_reply_to = in_reply_to.map(|id| format!(" in-reply-to=\"{id}\"")).unwrap_or_default();
    let from_name = from_name.map(|name| format!(" from-name=\"{name}\"")).unwrap_or_default();
    let config_dir = match sender {
        Identity::Claude { config_dir, .. } => format!(" {CONFIG_DIR_ATTR}\"{config_dir}\""),
        _ => String::new(),
    };
    format!("{OPEN} id=\"{message_id}\"{in_reply_to} from=\"{}\"{from_name}{config_dir}>\n{text}\n{CLOSE}", sender.address())
}

pub fn extract_id(frame: &str) -> Option<&str> {
    let prefix = "<cross-session-message id=\"";
    let start = frame.find(prefix)? + prefix.len();
    let rest = &frame[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

pub fn is_reply(frame: &str) -> bool {
    header(frame).is_some_and(|header| header.contains(" in-reply-to=\""))
}

fn header(frame: &str) -> Option<&str> {
    let end = frame.find('>')?;
    Some(&frame[..end])
}

pub fn extract_reply_metadata(frame: &str) -> Option<(&str, Target)> {
    let id = extract_id(frame)?;
    let from_prefix = "from=\"";
    let from_start = frame.find(from_prefix)? + from_prefix.len();
    let rest = &frame[from_start..];
    let from_end = rest.find('"')?;
    let from_val = &rest[..from_end];

    let mut parts = from_val.split_whitespace();
    let kind = parts.next()?;
    let addr = parts.next()?;

    let target = match kind {
        "claude" => {
            let attr = format!(" {CONFIG_DIR_ATTR}\"");
            let header = header(frame)?;
            let start = header.find(&attr)? + attr.len();
            let dir = &header[start..];
            Target::Claude { session_id: addr.to_string(), config_dir: dir[..dir.find('"')?].to_string() }
        }
        "codex" => Target::CodexId { thread_id: addr.to_string() },
        "agy" => Target::Agy { id_or_title: addr.to_string() },
        _ => return None,
    };
    Some((id, target))
}

/// Splits text into its complete cross-session frames. Text outside frames is ignored.
pub fn split(content: &str) -> Result<Vec<&str>> {
    let mut frames = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find(OPEN) {
        let frame_and_after = &rest[start..];
        let Some(end) = frame_and_after.find(CLOSE) else {
            bail!("cross-session frame is not closed");
        };
        let stop = end + CLOSE.len();
        frames.push(&frame_and_after[..stop]);
        rest = &frame_and_after[stop..];
    }
    Ok(frames)
}

#[cfg(test)]
#[path = "tests/frame/mod.rs"]
mod tests;
