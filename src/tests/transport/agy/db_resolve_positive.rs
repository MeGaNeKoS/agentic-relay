use super::*;
use crate::transport::agy::db::*;

#[test]
fn resolve_target_by_uuid_returns_uuid_directly() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("conversation_summaries.db");
    let uuid = "e373647e-a3ea-4811-b08a-9c474187410f";
    assert_eq!(resolve_target(&db_path, uuid).unwrap(), uuid);
}

#[test]
fn resolve_target_by_title_finds_conversation_id() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "e373647e-a3ea-4811-b08a-9c474187410f";
    let (summaries_db, _) = create_mock_agy_env(dir.path(), cid, "My Test Title");

    let resolved = resolve_target(&summaries_db, "My Test Title").unwrap();
    assert_eq!(resolved, cid);
}
