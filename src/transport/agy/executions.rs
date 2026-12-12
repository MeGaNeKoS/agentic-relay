use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

const LAST_STEP_INDEX_FIELD: u64 = 3;

/// Index of the last step of the latest execution that ends before `last_step`, read from
/// the conversation's executor metadata. `None` when no execution ends before it.
///
/// The Stop hook's `executionNum` is 0 on every fire, so the executor metadata rows are
/// the only per-turn record of where each turn ends.
pub fn turn_boundary(conversation_db: &Path, last_step: u64) -> Result<Option<u64>> {
    let conn = Connection::open_with_flags(conversation_db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening {}", conversation_db.display()))?;
    let mut statement = conn.prepare("SELECT data FROM executor_metadata")?;
    let rows = statement.query_map([], |row| row.get::<_, Vec<u8>>(0))?;
    let mut boundary = None;
    for data in rows {
        let end = last_step_index(&data?)?.context("executor metadata has no last step index")?;
        if end < last_step && boundary.is_none_or(|latest| end > latest) {
            boundary = Some(end);
        }
    }
    Ok(boundary)
}

fn read_varint(data: &[u8], pos: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let Some(byte) = data.get(*pos) else {
            bail!("protobuf varint runs past the end of the data");
        };
        *pos += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    bail!("protobuf varint is longer than 10 bytes")
}

pub fn last_step_index(data: &[u8]) -> Result<Option<u64>> {
    let mut pos = 0;
    let mut found = None;
    while pos < data.len() {
        let tag = read_varint(data, &mut pos)?;
        let field = tag >> 3;
        match tag & 0x7 {
            0 => {
                let value = read_varint(data, &mut pos)?;
                if field == LAST_STEP_INDEX_FIELD {
                    found = Some(value);
                }
            }
            1 => pos += 8,
            2 => {
                let len = usize::try_from(read_varint(data, &mut pos)?).context("protobuf length overflows")?;
                pos = pos.checked_add(len).context("protobuf length overflows")?;
            }
            5 => pos += 4,
            wire => bail!("unsupported protobuf wire type {wire} in executor metadata"),
        }
        if pos > data.len() {
            bail!("protobuf field runs past the end of the data");
        }
    }
    Ok(found)
}
