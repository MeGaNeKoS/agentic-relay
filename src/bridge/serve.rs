use std::sync::Arc;

use anyhow::Result;
use interprocess::local_socket::tokio::Stream;

use super::Bridge;
use crate::local_endpoint::{self, REQUEST_READ_TIMEOUT};
use crate::outcome::Outcome;
use crate::protocol::{Candidate, DeliveryMode, Request, Response, Target};

struct AskRequest {
    cli_pid: u32,
    caller_candidates: Vec<Candidate>,
    target: Target,
    text: String,
    wait: u16,
    mode: DeliveryMode,
}

pub async fn handle_client(conn: Stream, bridge: Arc<Bridge>) -> Result<()> {
    let response = match read_request(&conn).await {
        Ok((
            pid,
            Request::Ask {
                caller_candidates,
                target,
                text,
                wait,
            },
        )) => {
            return handle_ask(
                &conn,
                bridge,
                AskRequest {
                    cli_pid: pid,
                    caller_candidates,
                    target,
                    text,
                    wait,
                    mode: DeliveryMode::Default,
                },
            )
            .await;
        }
        Ok((
            pid,
            Request::AskWithMode {
                caller_candidates,
                target,
                text,
                wait,
                mode,
            },
        )) => {
            return handle_ask(
                &conn,
                bridge,
                AskRequest {
                    cli_pid: pid,
                    caller_candidates,
                    target,
                    text,
                    wait,
                    mode,
                },
            )
            .await;
        }
        Err(response) => response,
        Ok((
            cli_pid,
            Request::Send {
                message_id,
                caller_candidates,
                target,
                text,
            },
        )) => {
            let outcome = bridge
                .send(cli_pid, &message_id, &caller_candidates, &target, &text)
                .await;
            Response::from_outcome(message_id, outcome)
        }
        Ok((
            cli_pid,
            Request::SendWithMode {
                message_id,
                caller_candidates,
                target,
                text,
                mode,
            },
        )) => {
            let outcome = bridge
                .send_with_mode(
                    cli_pid,
                    &message_id,
                    &caller_candidates,
                    &target,
                    &text,
                    mode,
                )
                .await;
            Response::from_outcome(message_id, outcome)
        }
        Ok((
            cli_pid,
            Request::Reply {
                message_id,
                caller_candidates,
                text,
                in_reply_to,
                background,
            },
        )) => {
            match bridge
                .reply(
                    cli_pid,
                    &message_id,
                    &caller_candidates,
                    &text,
                    &in_reply_to,
                    background,
                )
                .await
            {
                Ok(None) => Response::Accepted { message_id },
                Ok(Some(outcome)) | Err(outcome) => Response::from_outcome(message_id, outcome),
            }
        }
        Ok((
            cli_pid,
            Request::ReplyWithMode {
                message_id,
                caller_candidates,
                text,
                in_reply_to,
                background,
                mode,
            },
        )) => {
            match bridge
                .reply_with_mode(super::send::ReplyRequest {
                    cli_pid,
                    message_id: &message_id,
                    candidates: &caller_candidates,
                    text: &text,
                    in_reply_to: &in_reply_to,
                    background,
                    mode,
                })
                .await
            {
                Ok(None) => Response::Accepted { message_id },
                Ok(Some(outcome)) | Err(outcome) => Response::from_outcome(message_id, outcome),
            }
        }
    };
    answer(&conn, &response).await
}

async fn handle_ask(conn: &Stream, bridge: Arc<Bridge>, request: AskRequest) -> Result<()> {
    let AskRequest {
        cli_pid,
        caller_candidates,
        target,
        text,
        wait,
        mode,
    } = request;
    let id = uuid::Uuid::new_v4().to_string();
    let rx = bridge.replies.register(&id).await;
    let outcome = bridge
        .send_with_mode(cli_pid, &id, &caller_candidates, &target, &text, mode)
        .await;
    let response = Response::from_outcome(id.clone(), outcome);
    let sent = answer(conn, &response).await;
    let forwarded = if sent.is_ok() && matches!(response, Response::Delivered { .. }) {
        super::replies::forward(conn, rx, std::time::Duration::from_secs(wait.into())).await
    } else {
        sent
    };
    bridge.replies.remove(&id).await;
    forwarded
}

async fn answer(conn: &Stream, response: &Response) -> Result<()> {
    local_endpoint::write_json_line(conn, &serde_json::to_string(response)?).await
}

fn failed_before_parsing(reason: String) -> Response {
    Response::from_outcome(String::new(), Outcome::failed(reason))
}

async fn read_request(conn: &Stream) -> Result<(u32, Request), Response> {
    let pid =
        local_endpoint::peer_pid(conn).map_err(|e| failed_before_parsing(format!("{e:#}")))?;
    let line = local_endpoint::read_json_line(conn, REQUEST_READ_TIMEOUT)
        .await
        .map_err(|e| failed_before_parsing(format!("reading the request: {e:#}")))?
        .ok_or_else(|| failed_before_parsing("incomplete request".into()))?;
    let request = serde_json::from_str(&line)
        .map_err(|e| failed_before_parsing(format!("malformed request: {e}")))?;
    Ok((pid, request))
}
