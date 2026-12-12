use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use uuid::Uuid;

use super::rpc;

pub const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(10);
const END_STREAM_FLAG: u8 = 0x02;
const ENVELOPE_HEADER_LEN: usize = 5;
const USER_INPUT_STEP: &str = "CORTEX_STEP_TYPE_USER_INPUT";

pub fn take_envelope(buffer: &mut Vec<u8>) -> Option<(u8, Vec<u8>)> {
    if buffer.len() < ENVELOPE_HEADER_LEN {
        return None;
    }
    let len = u32::from_be_bytes([buffer[1], buffer[2], buffer[3], buffer[4]]) as usize;
    let end = ENVELOPE_HEADER_LEN + len;
    if buffer.len() < end {
        return None;
    }
    let flags = buffer[0];
    let payload = buffer[ENVELOPE_HEADER_LEN..end].to_vec();
    buffer.drain(..end);
    Some((flags, payload))
}

pub fn envelope_body(value: &Value) -> Vec<u8> {
    let payload = value.to_string();
    let mut body = Vec::with_capacity(ENVELOPE_HEADER_LEN + payload.len());
    body.push(0);
    body.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    body.extend_from_slice(payload.as_bytes());
    body
}

pub fn mentions_message(update: &Value, message_id: &str) -> bool {
    let Some(steps) = update
        .pointer("/update/mainTrajectoryUpdate/stepsUpdate/steps")
        .and_then(Value::as_array)
    else {
        return false;
    };
    steps.iter().any(|step| {
        step.get("type").and_then(Value::as_str) == Some(USER_INPUT_STEP)
            && step
                .pointer("/userInput/items")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items.iter().any(|item| {
                        item.get("text")
                            .and_then(Value::as_str)
                            .is_some_and(|text| text.contains(message_id))
                    })
                })
    })
}

pub struct Subscription {
    response: reqwest::Response,
    buffer: Vec<u8>,
}

impl Subscription {
    pub async fn open(
        client: &reqwest::Client,
        port: u16,
        secret: &str,
        conversation_id: &str,
    ) -> Result<Self> {
        let body = json!({
            "conversationId": conversation_id,
            "subscriberId": Uuid::new_v4().to_string(),
        });
        tokio::time::timeout(SNAPSHOT_TIMEOUT, Self::handshake(client, port, secret, &body))
            .await
            .context("agy did not send the state snapshot in time")?
    }

    async fn handshake(
        client: &reqwest::Client,
        port: u16,
        secret: &str,
        body: &Value,
    ) -> Result<Self> {
        let mut response = client
            .post(rpc::method_url(port, "StreamAgentStateUpdates"))
            .header("Content-Type", "application/connect+json")
            .header("Connect-Protocol-Version", "1")
            .header("x-codeium-csrf-token", secret)
            .body(envelope_body(body))
            .send()
            .await
            .context("opening the agy state stream")?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED {
            bail!(rpc::NOT_STARTED_THROUGH_RELAY);
        }
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            bail!("StreamAgentStateUpdates returned HTTP {status}: {text}");
        }
        let mut buffer = Vec::new();
        loop {
            if take_envelope(&mut buffer).is_some() {
                return Ok(Self { response, buffer });
            }
            match response.chunk().await.context("reading the agy state stream")? {
                Some(bytes) => buffer.extend_from_slice(&bytes),
                None => bail!("agy closed the state stream before sending a snapshot"),
            }
        }
    }

    /// Returns `Ok(true)` when a user input step carrying `message_id` arrives,
    /// `Ok(false)` when `timeout` passes first.
    pub async fn wait_for_message(&mut self, message_id: &str, timeout: Duration) -> Result<bool> {
        let deadline = Instant::now() + timeout;
        loop {
            while let Some((flags, payload)) = take_envelope(&mut self.buffer) {
                if flags & END_STREAM_FLAG != 0 {
                    bail!("agy ended the state stream before the message was confirmed");
                }
                let update: Value = serde_json::from_slice(&payload)
                    .context("parsing an agy state stream envelope")?;
                if mentions_message(&update, message_id) {
                    return Ok(true);
                }
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(false);
            }
            match tokio::time::timeout(remaining, self.response.chunk()).await {
                Err(_) => return Ok(false),
                Ok(Ok(Some(bytes))) => self.buffer.extend_from_slice(&bytes),
                Ok(Ok(None)) => {
                    bail!("agy closed the state stream before the message was confirmed")
                }
                Ok(Err(e)) => return Err(e).context("reading the agy state stream"),
            }
        }
    }
}
