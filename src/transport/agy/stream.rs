use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

use super::rpc;

pub const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(10);
const IDLE_TIMEOUT: Duration = Duration::from_secs(120);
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
        let (mut subscription, snapshot) = tokio::time::timeout(SNAPSHOT_TIMEOUT, Self::handshake(client, port, secret, &body))
            .await
            .context("agy did not send the state snapshot in time")??;
        tokio::time::timeout(IDLE_TIMEOUT, subscription.wait_until_idle(snapshot))
            .await.context("agy stayed busy for 120 seconds, nothing sent")??;
        Ok(subscription)
    }

    async fn handshake(
        client: &reqwest::Client,
        port: u16,
        secret: &str,
        body: &Value,
    ) -> Result<(Self, Value)> {
        let response = client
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
        let mut subscription = Self { response, buffer: Vec::new() };
        let snapshot = subscription.next_update().await?;
        Ok((subscription, snapshot))
    }

    async fn next_update(&mut self) -> Result<Value> {
        loop {
            if let Some((flags, payload)) = take_envelope(&mut self.buffer) {
                if flags & END_STREAM_FLAG != 0 {
                    bail!("agy ended the state stream");
                }
                return serde_json::from_slice(&payload).context("parsing an agy state stream envelope");
            }
            match self.response.chunk().await.context("reading the agy state stream")? {
                Some(bytes) => self.buffer.extend_from_slice(&bytes),
                None => bail!("agy closed the state stream"),
            }
        }
    }

    async fn wait_until_idle(&mut self, mut update: Value) -> Result<()> {
        while update.pointer("/update/fullyIdle").and_then(Value::as_bool) != Some(true) {
            update = self.next_update().await?;
        }
        Ok(())
    }

    pub async fn wait_for_message(&mut self, message_id: &str, timeout: Duration) -> Result<bool> {
        let confirmation = async {
            while !mentions_message(&self.next_update().await?, message_id) {}
            Ok(true)
        };
        tokio::time::timeout(timeout, confirmation).await.unwrap_or(Ok(false))
    }
}
