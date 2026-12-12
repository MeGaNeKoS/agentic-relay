use std::collections::HashMap;
use std::time::Duration;

use interprocess::local_socket::tokio::Stream;
use tokio::sync::{Mutex, oneshot};

use crate::local_endpoint;
use crate::outcome::Outcome;

pub(super) struct Reply {
    frame: String,
    receipt: oneshot::Sender<bool>,
}

#[derive(Default)]
pub(super) struct Replies(Mutex<HashMap<String, oneshot::Sender<Reply>>>);

impl Replies {
    pub async fn register(&self, id: &str) -> oneshot::Receiver<Reply> {
        let (tx, rx) = oneshot::channel();
        self.0.lock().await.insert(id.to_owned(), tx);
        rx
    }

    pub async fn remove(&self, id: &str) {
        self.0.lock().await.remove(id);
    }

    pub async fn deliver(&self, original: &str, frame: &str) -> Option<Outcome> {
        let tx = self.0.lock().await.remove(original)?;
        let (receipt, received) = oneshot::channel();
        tx.send(Reply { frame: frame.to_owned(), receipt }).ok()?;
        match received.await {
            Ok(true) => Some(Outcome::Delivered { note: Some("direct reply".into()) }),
            Ok(false) => Some(Outcome::may_not_have_landed("lost connection writing the direct reply")),
            Err(_) => None,
        }
    }
}

pub(super) async fn forward(conn: &Stream, rx: oneshot::Receiver<Reply>, wait: Duration) -> anyhow::Result<()> {
    let ready = local_endpoint::read_json_line(conn, local_endpoint::REQUEST_READ_TIMEOUT).await?;
    anyhow::ensure!(ready.as_deref().map(str::trim) == Some(crate::protocol::READY), "waiting client disconnected");
    let reply = tokio::select! {
        reply = rx => reply?,
        _ = local_endpoint::read_json_line(conn, wait) => {
            return local_endpoint::write_json_line(conn, "null").await;
        }
    };
    let line = serde_json::to_string(&reply.frame)?;
    let written = local_endpoint::write_json_line(conn, &line).await;
    if reply.receipt.send(written.is_ok()).is_err() {
        tracing::warn!("direct reply sender disconnected");
    }
    written
}
