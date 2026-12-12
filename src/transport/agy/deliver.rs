use anyhow::{Context, Result};
use serde_json::json;
use std::path::Path;
use std::time::Duration;

use super::log::find_live_process_for_conversation;
use super::rpc;
use super::secret::read_secret;
use super::stream::Subscription;
use crate::frame;
use crate::outcome::Outcome;
use crate::process;

const POST_TIMEOUT: Duration = Duration::from_secs(30);
const CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(600);

pub async fn deliver(app_data_dir: &Path, conversation_id: &str, frame: &str) -> Outcome {
    let secret = match read_secret() {
        Ok(secret) => secret,
        Err(e) => return Outcome::failed(format!("could not read relay secret: {e:#}")),
    };
    deliver_with(app_data_dir, conversation_id, frame, &secret, process::start_time).await
}

pub async fn deliver_with(
    app_data_dir: &Path,
    conversation_id: &str,
    frame: &str,
    secret: &str,
    start_time: impl Fn(u32) -> Result<Option<u64>>,
) -> Outcome {
    match deliver_inner(app_data_dir, conversation_id, frame, secret, start_time).await {
        Ok(outcome) => outcome,
        Err(e) => Outcome::failed(format!("{e:#}")),
    }
}

async fn deliver_inner(
    app_data_dir: &Path,
    conversation_id: &str,
    frame: &str,
    secret: &str,
    start_time: impl Fn(u32) -> Result<Option<u64>>,
) -> Result<Outcome> {
    let message_id = frame::extract_id(frame)
        .filter(|id| !id.is_empty())
        .context("frame does not contain a message id")?;
    let log_dir = app_data_dir.join("log");
    let process = match find_live_process_for_conversation(&log_dir, conversation_id, start_time) {
        Ok(process) => process,
        Err(e) => return Ok(Outcome::failed(format!("not reachable: {e:#}"))),
    };
    let port = process.http_port;

    let client = reqwest::Client::builder()
        .timeout(POST_TIMEOUT)
        .build()
        .context("building the agy HTTP client")?;

    let Some(label) = process.selected_label.as_deref() else {
        return Ok(Outcome::failed(format!(
            "agy process {} logged no selected model override",
            process.pid
        )));
    };
    let model = match rpc::model_for_label(&client, port, secret, label).await {
        Ok(model) => model,
        Err(e) => return Ok(Outcome::failed(format!("{e:#}"))),
    };

    let stream_client = reqwest::Client::new();
    let mut subscription = match Subscription::open(&stream_client, port, secret, conversation_id).await {
        Ok(subscription) => subscription,
        Err(e) => return Ok(Outcome::failed(format!("{e:#}"))),
    };

    let body = json!({
        "cascadeId": conversation_id,
        "items": [{ "text": frame }],
        "cascadeConfig": {
            "plannerConfig": {
                "requestedModel": { "model": model }
            }
        }
    });
    let response = match rpc::post(&client, port, secret, "SendUserCascadeMessage", &body).await {
        Ok(response) => response,
        Err(e) if e.is_timeout() => {
            return Ok(Outcome::may_not_have_landed(format!(
                "no response to SendUserCascadeMessage within {} s",
                POST_TIMEOUT.as_secs()
            )));
        }
        Err(e) => {
            return Ok(Outcome::failed(format!(
                "failed to send to agy language server at port {port}: {e:#}"
            )));
        }
    };
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(Outcome::failed(rpc::NOT_STARTED_THROUGH_RELAY));
    }
    if !status.is_success() {
        let text = response.text().await.unwrap_or_default();
        return Ok(Outcome::failed(format!(
            "SendUserCascadeMessage returned HTTP {status}: {text}"
        )));
    }

    match subscription.wait_for_message(message_id, CONFIRMATION_TIMEOUT).await {
        Ok(true) => Ok(Outcome::delivered()),
        Ok(false) => Ok(Outcome::may_not_have_landed(format!(
            "no user input step with message id {message_id} within {} s",
            CONFIRMATION_TIMEOUT.as_secs()
        ))),
        Err(e) => Ok(Outcome::may_not_have_landed(format!("{e:#}"))),
    }
}

