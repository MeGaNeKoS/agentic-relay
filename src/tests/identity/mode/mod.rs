mod agy_allowlist;
mod agy_unmapped;
mod claude_allowlist;
mod claude_unmapped;
mod transcript_beyond_chunk;
mod transcript_latest;
mod transcript_none;

use std::path::Path;

pub(super) fn write_transcript(config_dir: &Path, session_id: &str, lines: &[String]) -> std::path::PathBuf {
    let project = config_dir.join("projects").join("F--project");
    std::fs::create_dir_all(&project).unwrap();
    let path = project.join(format!("{session_id}.jsonl"));
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    path
}

pub(super) fn mode_record(value: &str) -> String {
    format!(r#"{{"type":"permission-mode","permissionMode":"{value}","sessionId":"s1"}}"#)
}

pub(super) fn user_entry(value: &str) -> String {
    format!(r#"{{"parentUuid":null,"type":"user","permissionMode":"{value}","message":{{"role":"user","content":"hi"}}}}"#)
}

pub(super) fn assistant_entry() -> String {
    r#"{"type":"assistant","message":{"role":"assistant","content":"ok"}}"#.to_string()
}
