use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use serde_json::{Value, json};

pub const NOT_STARTED_THROUGH_RELAY: &str = "the session was not started through relay agy";

pub fn method_url(port: u16, method: &str) -> String {
    format!("http://127.0.0.1:{port}/exa.language_server_pb.LanguageServerService/{method}")
}

pub async fn post(
    client: &reqwest::Client,
    port: u16,
    secret: &str,
    method: &str,
    body: &Value,
) -> reqwest::Result<reqwest::Response> {
    client
        .post(method_url(port, method))
        .header("Content-Type", "application/json")
        .header("x-codeium-csrf-token", secret)
        .json(body)
        .send()
        .await
}

/// The model enum of the model the language server lists under `label`.
pub async fn model_for_label(
    client: &reqwest::Client,
    port: u16,
    secret: &str,
    label: &str,
) -> Result<String> {
    let response = post(client, port, secret, "GetCascadeModelConfigData", &json!({}))
        .await
        .context("sending GetCascadeModelConfigData")?;
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED {
        bail!(NOT_STARTED_THROUGH_RELAY);
    }
    if !status.is_success() {
        let text = response.text().await.unwrap_or_default();
        bail!("GetCascadeModelConfigData returned HTTP {status}: {text}");
    }
    let body: Value = response.json().await.context("reading GetCascadeModelConfigData response")?;
    body["clientModelConfigs"]
        .as_array()
        .context("GetCascadeModelConfigData response has no clientModelConfigs")?
        .iter()
        .find(|config| config["label"].as_str() == Some(label))
        .and_then(|config| config.pointer("/modelOrAlias/model"))
        .and_then(Value::as_str)
        .filter(|model| !model.is_empty())
        .map(str::to_string)
        .with_context(|| format!("GetCascadeModelConfigData lists no model labelled {label:?}"))
}

