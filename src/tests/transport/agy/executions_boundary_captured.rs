use crate::transport::agy::executions::turn_boundary;
use rusqlite::Connection;

/// Executor metadata prefixes captured from a seven-turn conversation. Their last step
/// indices are 1, 17, 19, 23, 25, 27 and 29.
const CAPTURED_ROWS: [&[u8]; 7] = [
    &[0x08, 0x04, 0x10, 0x01, 0x18, 0x01],
    &[0x08, 0x04, 0x10, 0x08, 0x18, 0x11],
    &[0x08, 0x04, 0x10, 0x01, 0x18, 0x13],
    &[0x08, 0x04, 0x10, 0x02, 0x18, 0x17],
    &[0x08, 0x04, 0x10, 0x01, 0x18, 0x19],
    &[0x08, 0x04, 0x10, 0x01, 0x18, 0x1B],
    &[0x08, 0x04, 0x10, 0x01, 0x18, 0x1D],
];

#[test]
fn boundary_for_each_captured_turn_is_the_previous_turn_end() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("conv.db");
    let conn = Connection::open(&db).unwrap();
    conn.execute_batch("CREATE TABLE executor_metadata (idx INTEGER PRIMARY KEY, data BLOB NOT NULL);")
        .unwrap();
    for (idx, data) in CAPTURED_ROWS.iter().enumerate() {
        conn.execute("INSERT INTO executor_metadata (idx, data) VALUES (?1, ?2)", (idx as i64, *data))
            .unwrap();
    }

    assert_eq!(turn_boundary(&db, 1).unwrap(), None);
    assert_eq!(turn_boundary(&db, 2).unwrap(), Some(1));
    assert_eq!(turn_boundary(&db, 20).unwrap(), Some(19));
    assert_eq!(turn_boundary(&db, 29).unwrap(), Some(27));
}
