use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct TranscriptRecord {
    pub step_index: u64,
    #[serde(default)]
    pub source: String,
    #[serde(rename = "type", default)]
    pub record_type: String,
    #[serde(default)]
    pub content: String,
}

pub fn read(path: &Path) -> Result<Vec<TranscriptRecord>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("reading transcript at {}", path.display()))?;
    content
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| {
            serde_json::from_str(line)
                .with_context(|| format!("parsing {} line {}", path.display(), i + 1))
        })
        .collect()
}

/// The records of the turn that starts after step `boundary`; the whole transcript
/// when there is no boundary.
pub fn turn_since(records: &[TranscriptRecord], boundary: Option<u64>) -> Vec<&TranscriptRecord> {
    records
        .iter()
        .filter(|record| boundary.is_none_or(|b| record.step_index > b))
        .collect()
}
