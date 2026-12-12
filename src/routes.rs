use std::sync::Mutex;

use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::identity::Identity;
use crate::process::Ancestor;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    pub identity: Identity,
    process: Option<(u32, u64)>,
}

impl Endpoint {
    pub fn new(identity: Identity, process: Option<Ancestor>) -> Self {
        Self { identity, process: process.map(|p| (p.pid, p.start)) }
    }

    pub fn matches(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }
        let (Identity::Claude { session_id, config_dir }, Identity::Claude { session_id: id, config_dir: dir }) =
            (&self.identity, &other.identity) else { return false };
        if session_id != id || self.process.is_none() || self.process != other.process {
            return false;
        }
        let sessions = crate::transport::claude::sessions_dir;
        matches!((sessions(config_dir).canonicalize(), sessions(dir).canonicalize()), (Ok(a), Ok(b)) if a == b)
    }

    pub fn claude_process(&self) -> Result<Ancestor> {
        let (pid, start) = self.process.context("missing Claude process identity")?;
        Ok(Ancestor { pid, start })
    }
}

pub struct Routes(Mutex<Connection>);

impl Routes {
    pub fn open() -> Result<Self> {
        let dir = dirs::data_local_dir().context("cannot locate local app data")?.join("relay");
        std::fs::create_dir_all(&dir)?;
        Self::new(Connection::open(dir.join("routes.sqlite3"))?)
    }

    pub fn new(db: Connection) -> Result<Self> {
        db.execute_batch("CREATE TABLE IF NOT EXISTS routes (
            message_id TEXT PRIMARY KEY NOT NULL,
            sender TEXT NOT NULL,
            recipient TEXT NOT NULL
        ) WITHOUT ROWID;")?;
        Ok(Self(Mutex::new(db)))
    }

    pub fn record(&self, id: &str, sender: &Endpoint, recipient: &Endpoint) -> Result<()> {
        let db = self.0.lock().map_err(|_| anyhow::anyhow!("route database unavailable"))?;
        db.execute("INSERT INTO routes(message_id,sender,recipient) VALUES (?1,?2,?3)",
            params![id, serde_json::to_string(sender)?, serde_json::to_string(recipient)?])
            .context("cannot record reply route")?;
        Ok(())
    }

    pub fn sender(&self, id: &str, caller: &Endpoint) -> Result<Endpoint> {
        let db = self.0.lock().map_err(|_| anyhow::anyhow!("route database unavailable"))?;
        let (sender, recipient): (String, String) = db.query_row(
            "SELECT sender,recipient FROM routes WHERE message_id=?1", [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?.context("unknown reply ID")?;
        ensure!(serde_json::from_str::<Endpoint>(&recipient)?.matches(caller), "only the original recipient can reply");
        Ok(serde_json::from_str(&sender)?)
    }

    pub fn forget(&self, id: &str) -> Result<()> {
        let db = self.0.lock().map_err(|_| anyhow::anyhow!("route database unavailable"))?;
        db.execute("DELETE FROM routes WHERE message_id=?1", [id])?;
        Ok(())
    }
}
