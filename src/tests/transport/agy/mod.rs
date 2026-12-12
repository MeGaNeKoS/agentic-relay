mod db_answered_negative;
mod db_answered_positive;
mod db_resolve_negative;
mod db_resolve_positive;
mod db_title_positive;
mod deliver_label_missing;
mod deliver_selection_missing;
mod deliver_no_live_process;
mod deliver_positive;
mod deliver_post_unauthorized;
mod deliver_stream_closed;
mod deliver_unauthorized;
mod executions_boundary_captured;
mod executions_boundary_first;
mod executions_boundary_positive;
mod executions_last_step_negative;
mod executions_last_step_positive;
mod log_find_positive;
mod log_negative;
mod log_parse_headerless;
mod log_parse_positive;
mod log_selected_label_negative;
mod log_tool_permission_negative;
mod log_tool_permission_positive;
mod log_selected_label_positive;
mod log_resume_positive;
mod secret_negative;
mod secret_positive;
mod secret_race_positive;
mod stop_hook_body_negative;
mod stop_hook_body_no_tool_call;
mod stop_hook_body_positive;
mod stop_hook_frames_negative;
mod stop_hook_frames_positive;
mod stream_envelope_negative;
mod stream_envelope_positive;
mod stream_mentions_negative;
mod stream_mentions_positive;
mod transcript_negative;
mod transcript_turn_positive;

use rusqlite::Connection;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::transport::agy::stream::envelope_body;

pub(super) const MESSAGE_ID: &str = "m1";
pub(super) const FRAME: &str =
    "<cross-session-message id=\"m1\" from=\"claude s1\" from-config-dir=\"C:/cfg\">\nhello\n</cross-session-message>";
pub(super) const CONVERSATION_ID: &str = "e373647e-a3ea-4811-b08a-9c474187410f";

pub(super) const SELECTED_LABEL: &str = "Gemini 3.8 Flash (Medium)";

pub(super) const MODEL_RESPONSE: &str = r#"{"clientModelConfigs":[{"label":"Gemini 3.8 Flash (Medium)","modelOrAlias":{"model":"MODEL_TEST"},"supportsImages":true,"isRecommended":false},{"label":"Gemini 3.8 Flash (High)","modelOrAlias":{"model":"MODEL_PLACEHOLDER_M318"},"supportsImages":true,"isRecommended":false}]}"#;

/// Answers the model request that starts every delivery.
pub(super) async fn serve_model(listener: &TcpListener) {
    let (mut socket, _) = listener.accept().await.unwrap();
    let (head, _) = read_request(&mut socket).await;
    assert!(head.contains("GetCascadeModelConfigData"), "{head}");
    respond(&mut socket, "200 OK", MODEL_RESPONSE).await;
}

pub(super) fn create_mock_agy_env(
    root: &Path,
    conversation_id: &str,
    title: &str,
) -> (PathBuf, PathBuf) {
    let conv_dir = root.join("conversations");
    std::fs::create_dir_all(&conv_dir).unwrap();
    let log_dir = root.join("log");
    std::fs::create_dir_all(&log_dir).unwrap();

    let summaries_db = root.join("conversation_summaries.db");
    let conn = Connection::open(&summaries_db).unwrap();
    conn.execute_batch(
        "CREATE TABLE conversation_summaries (conversation_id TEXT PRIMARY KEY, title TEXT NOT NULL DEFAULT '');"
    ).unwrap();
    if !title.is_empty() {
        conn.execute(
            "INSERT INTO conversation_summaries (conversation_id, title) VALUES (?1, ?2)",
            [conversation_id, title],
        )
        .unwrap();
    }

    let conv_db = conv_dir.join(format!("{conversation_id}.db"));
    let conn_conv = Connection::open(&conv_db).unwrap();
    conn_conv.execute_batch(
        "CREATE TABLE steps (idx INTEGER PRIMARY KEY, step_type INTEGER NOT NULL, status INTEGER NOT NULL, step_payload BLOB);"
    ).unwrap();
    conn_conv
        .execute(
            "INSERT INTO steps (idx, step_type, status, step_payload) VALUES (0, 14, 3, ?1)",
            [b"initial prompt"],
        )
        .unwrap();

    (summaries_db, conv_db)
}

pub(super) fn write_cli_log(
    log_dir: &Path,
    file_name: &str,
    pid: u32,
    http_port: u16,
    conversation_id: Option<&str>,
) -> u64 {
    write_cli_log_selecting(log_dir, file_name, pid, http_port, conversation_id, &[SELECTED_LABEL])
}

/// Writes a CLI log with one "Propagating selected model override" line per entry of `selections`.
pub(super) fn write_cli_log_selecting(
    log_dir: &Path,
    file_name: &str,
    pid: u32,
    http_port: u16,
    conversation_id: Option<&str>,
    selections: &[&str],
) -> u64 {
    let conv_line = match conversation_id {
        Some(cid) => format!(
            "I1009 09:50:40.677379      67 server.go:1283] Starting conversation update stream for {cid}\n"
        ),
        None => String::new(),
    };
    let selection_lines: String = selections
        .iter()
        .map(|label| {
            format!(
                "I1010 13:35:01.411059     310 model_config_manager.go:328] Propagating selected model override to backend: label=\"{label}\"\n"
            )
        })
        .collect();
    let content = format!(
        "I1009 09:50:37.814624       1 resolver.go:85] Model ID gemini-3.8-flash-medium\n\
         I1009 09:50:37.815137       1 resolver.go:111] Model resolved via default\n\
         I1009 09:50:37.815664      67 server.go:1624] Starting language server process with pid {pid}\n\
         I1009 09:50:37.834069      67 server.go:643] Language server listening on random port at 19510 for HTTPS (gRPC)\n\
         I1009 09:50:37.836146      67 server.go:651] Language server listening on random port at {http_port} for HTTP\n\
         {selection_lines}\
         {conv_line}"
    );
    let path = log_dir.join(file_name);
    std::fs::write(&path, content).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    crate::transport::agy::log::file_creation_time(&file).unwrap()
}

/// Reads one HTTP request and returns its head and body.
pub(super) async fn read_request(socket: &mut TcpStream) -> (String, String) {
    let mut data = Vec::new();
    let head_end = loop {
        let mut chunk = [0u8; 1024];
        let n = socket.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request head");
        data.extend_from_slice(&chunk[..n]);
        if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
    };
    let head = String::from_utf8_lossy(&data[..head_end]).to_string();
    let length = head
        .lines()
        .find(|line| line.to_ascii_lowercase().starts_with("content-length:"))
        .map_or(0, |line| line["content-length:".len()..].trim().parse::<usize>().unwrap());
    while data.len() < head_end + length {
        let mut chunk = [0u8; 1024];
        let n = socket.read(&mut chunk).await.unwrap();
        assert!(n > 0, "connection closed before the request body");
        data.extend_from_slice(&chunk[..n]);
    }
    let body = String::from_utf8_lossy(&data[head_end..head_end + length]).to_string();
    (head, body)
}

pub(super) async fn respond(socket: &mut TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    socket.write_all(response.as_bytes()).await.unwrap();
}

/// Opens a state stream response and sends its snapshot envelope. The stream stays
/// open until the socket is dropped.
pub(super) async fn open_state_stream(socket: &mut TcpStream) {
    socket
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/connect+json\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let snapshot = serde_json::json!({"update": {"conversationId": CONVERSATION_ID, "fullyIdle": true}});
    socket.write_all(&envelope_body(&snapshot)).await.unwrap();
}

pub(super) fn user_input_envelope(text: &str) -> Vec<u8> {
    envelope_body(&serde_json::json!({
        "update": {"mainTrajectoryUpdate": {"stepsUpdate": {
            "indices": [2],
            "steps": [{
                "type": "CORTEX_STEP_TYPE_USER_INPUT",
                "userInput": {"items": [{"text": text}]}
            }]
        }}}
    }))
}

pub(super) fn record(
    step_index: u64,
    source: &str,
    record_type: &str,
    content: &str,
) -> crate::transport::agy::transcript::TranscriptRecord {
    crate::transport::agy::transcript::TranscriptRecord {
        step_index,
        source: source.to_string(),
        record_type: record_type.to_string(),
        content: content.to_string(),
    }
}
