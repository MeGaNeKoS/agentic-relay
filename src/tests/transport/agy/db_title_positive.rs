use super::*;
use crate::transport::agy::db::*;

#[test]
fn title_by_id_reads_title_when_present() {
    let dir = tempfile::tempdir().unwrap();
    let cid = "e373647e-a3ea-4811-b08a-9c474187410f";
    let (summaries_db, _) = create_mock_agy_env(dir.path(), cid, "My Task");

    let title = title_by_id(&summaries_db, cid).unwrap();
    assert_eq!(title.as_deref(), Some("My Task"));
}

#[test]
fn title_by_id_returns_none_for_unknown_id() {
    let dir = tempfile::tempdir().unwrap();
    let (summaries_db, _) = create_mock_agy_env(
        dir.path(),
        "e373647e-a3ea-4811-b08a-9c474187410f",
        "My Task",
    );

    let title = title_by_id(&summaries_db, "nonexistent-id").unwrap();
    assert_eq!(title, None);
}
