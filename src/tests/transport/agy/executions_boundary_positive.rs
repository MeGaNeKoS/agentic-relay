use crate::transport::agy::executions::turn_boundary;
use rusqlite::Connection;

#[test]
fn boundary_is_the_end_of_the_latest_execution_before_the_last_step() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("conv.db");
    let conn = Connection::open(&db).unwrap();
    conn.execute_batch("CREATE TABLE executor_metadata (idx INTEGER PRIMARY KEY, data BLOB NOT NULL);")
        .unwrap();
    conn.execute("INSERT INTO executor_metadata (idx, data) VALUES (0, ?1)", [[0x08u8, 0x04, 0x18, 0x01].as_slice()])
        .unwrap();
    conn.execute("INSERT INTO executor_metadata (idx, data) VALUES (1, ?1)", [[0x08u8, 0x04, 0x18, 0x04].as_slice()])
        .unwrap();

    assert_eq!(turn_boundary(&db, 4).unwrap(), Some(1));
    assert_eq!(turn_boundary(&db, 6).unwrap(), Some(4));
}
