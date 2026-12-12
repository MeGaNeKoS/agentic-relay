use super::*;
use crate::transport::agy::db::*;

#[test]
fn resolve_target_with_missing_title_fails() {
    let dir = tempfile::tempdir().unwrap();
    let (summaries_db, _) = create_mock_agy_env(dir.path(), "c1", "Task One");

    let err = resolve_target(&summaries_db, "Nonexistent Title").unwrap_err();
    assert!(
        err.to_string().contains("no conversation found with title"),
        "{err:#}"
    );
}

#[test]
fn resolve_target_with_duplicate_titles_is_refused_with_candidates() {
    let dir = tempfile::tempdir().unwrap();
    let (summaries_db, _) = create_mock_agy_env(dir.path(), "c1", "Shared Title");

    let conn = rusqlite::Connection::open(&summaries_db).unwrap();
    conn.execute(
        "INSERT INTO conversation_summaries (conversation_id, title) VALUES (?1, ?2)",
        ["c2", "Shared Title"],
    )
    .unwrap();

    let err = resolve_target(&summaries_db, "Shared Title").unwrap_err();
    assert!(
        err.to_string().contains("matches multiple conversations"),
        "{err:#}"
    );
    assert!(
        err.to_string().contains("c1") && err.to_string().contains("c2"),
        "{err:#}"
    );
}
