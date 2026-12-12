use anyhow::{Context, Result};
use serde::Deserialize;
use std::io::Read;
use std::path::PathBuf;
use tracing::{error, info};

use super::db;
use super::executions::turn_boundary;
use super::transcript::{self, TranscriptRecord};
use crate::client;
use crate::frame;
use crate::logging;
use crate::protocol::{Candidate, Response};

const MODEL_STOP: &str = "model_stop";
const NO_TOOL_CALL: &str = "NO_TOOL_CALL";
const NO_MODEL_RESPONSE: &str = "turn ended: model_stop, but no model response was recorded";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopHookInput {
    pub conversation_id: String,
    pub transcript_path: PathBuf,
    pub termination_reason: String,
    pub error: Option<String>,
}

pub async fn run_stop() -> Result<()> {
    logging::init()?;
    let mut stdin = String::new();
    std::io::stdin()
        .read_to_string(&mut stdin)
        .context("reading Stop hook input from stdin")?;
    let input: StopHookInput = serde_json::from_str(&stdin).context("parsing Stop hook input")?;
    handle_stop(&input).await.inspect_err(|e| {
        error!("Stop hook for conversation {} failed: {e:#}", input.conversation_id);
    })
}

async fn handle_stop(input: &StopHookInput) -> Result<()> {
    let app_data_dir = db::app_data_dir()?;
    let conversation_db = db::conversation_db_path(&app_data_dir, &input.conversation_id);
    let records = transcript::read(&input.transcript_path)?;
    let last_step = records.iter().map(|record| record.step_index).max().unwrap_or(0);
    let boundary = turn_boundary(&conversation_db, last_step)?;
    let turn = transcript::turn_since(&records, boundary);

    let frames = frames_in(&turn)?;
    if frames.is_empty() {
        return Ok(());
    }
    let body = reply_body(&turn, input);
    let candidates = vec![Candidate::Agy {
        conversation_id: input.conversation_id.clone(),
    }];
    for frame_id in frames {
        match client::send_reply(candidates.clone(), body.clone(), frame_id.clone()).await {
            Ok(Response::Accepted { .. }) => info!("reply to {frame_id} accepted by the relay bridge"),
            Ok(other) => error!("reply to {frame_id} was not accepted: {other:?}"),
            Err(e) => error!("reply to {frame_id} could not reach the relay bridge: {e:#}"),
        }
    }
    Ok(())
}

pub(super) fn frames_in(turn: &[&TranscriptRecord]) -> Result<Vec<String>> {
    let mut frames = Vec::new();
    for record in turn.iter().filter(|record| record.record_type == "USER_INPUT") {
        let at_step = || format!("cross-session frame in step {}", record.step_index);
        for text in frame::split(&record.content).with_context(at_step)? {
            if frame::is_reply(text) {
                continue;
            }
            let id = frame::extract_id(text)
                .with_context(|| format!("malformed {}", at_step()))?;
            frames.push(id.to_string());
        }
    }
    Ok(frames)
}

pub(super) fn reply_body(turn: &[&TranscriptRecord], input: &StopHookInput) -> String {
    let mut inputs = turn.iter().filter(|record| record.record_type == "USER_INPUT");
    if let Some(first) = inputs.next()
        && (inputs.next().is_some() || frame::split(&first.content).is_ok_and(|frames| frames.len() > 1))
    {
        return "turn ended: multiple inputs shared this turn, automatic answer withheld".to_string();
    }
    if matches!(input.termination_reason.as_str(), MODEL_STOP | NO_TOOL_CALL) {
        return turn
            .iter()
            .rev()
            .find(|record| {
                record.source == "MODEL"
                    && record.record_type == "PLANNER_RESPONSE"
                    && !record.content.trim().is_empty()
            })
            .map_or_else(|| NO_MODEL_RESPONSE.to_string(), |record| record.content.clone());
    }
    match &input.error {
        Some(error) => format!("turn ended: {}: {error}", input.termination_reason),
        None => format!("turn ended: {}", input.termination_reason),
    }
}
