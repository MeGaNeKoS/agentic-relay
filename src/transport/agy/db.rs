use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};

pub fn app_data_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("could not resolve the home directory")?;
    Ok(home.join(".gemini").join("antigravity-cli"))
}

pub fn summaries_db_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("conversation_summaries.db")
}

pub fn conversation_db_path(app_data_dir: &Path, conversation_id: &str) -> PathBuf {
    app_data_dir.join("conversations").join(format!("{conversation_id}.db"))
}

pub fn title_by_id(db_path: &Path, conversation_id: &str) -> Result<Option<String>> {
    if !db_path.exists() {
        return Ok(None);
    }
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening {}", db_path.display()))?;
    let mut stmt =
        conn.prepare("SELECT title FROM conversation_summaries WHERE conversation_id = ?1")?;
    let mut rows = stmt.query([conversation_id])?;
    if let Some(row) = rows.next()? {
        let title: String = row.get(0)?;
        if title.is_empty() {
            Ok(None)
        } else {
            Ok(Some(title))
        }
    } else {
        Ok(None)
    }
}

pub fn resolve_target(db_path: &Path, id_or_title: &str) -> Result<String> {
    if uuid::Uuid::parse_str(id_or_title).is_ok() {
        return Ok(id_or_title.to_string());
    }
    if !db_path.exists() {
        bail!(
            "conversation_summaries.db does not exist at {}",
            db_path.display()
        );
    }
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening {}", db_path.display()))?;
    let mut stmt =
        conn.prepare("SELECT conversation_id FROM conversation_summaries WHERE title = ?1")?;
    let rows = stmt.query_map([id_or_title], |row| row.get::<_, String>(0))?;
    let mut matched = Vec::new();
    for r in rows {
        matched.push(r?);
    }
    match matched.len() {
        0 => bail!("no conversation found with title {id_or_title:?}"),
        1 => Ok(matched.remove(0)),
        _ => bail!(
            "title {id_or_title:?} matches multiple conversations: {}",
            matched.join(", ")
        ),
    }
}

/// Whether a reply to `frame_id` is already a user input step of the conversation.
pub fn answered_before(app_data_dir: &Path, conversation_id: &str, frame_id: &str) -> Result<bool> {
    let conversation_db = conversation_db_path(app_data_dir, conversation_id);
    if !conversation_db.exists() {
        bail!(
            "conversation database does not exist at {}",
            conversation_db.display()
        );
    }
    let conn = Connection::open_with_flags(&conversation_db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening {}", conversation_db.display()))?;
    let needle = format!("in-reply-to=\"{frame_id}\"");
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM steps WHERE step_type = 14 AND instr(step_payload, ?1) > 0",
        [needle],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}
