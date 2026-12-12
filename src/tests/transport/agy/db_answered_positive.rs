use super::*;
use crate::transport::agy::db::answered_before;

#[test]
fn answered_before_finds_a_reply_recorded_as_a_user_input_step() {
    let dir = tempfile::tempdir().unwrap();
    let (_, conv_db) = create_mock_agy_env(dir.path(), CONVERSATION_ID, "My Task");
    let conn = Connection::open(&conv_db).unwrap();
    conn.execute(
        "INSERT INTO steps (idx, step_type, status, step_payload) VALUES (1, 14, 3, ?1)",
        [b"<cross-session-message id=\"r1\" in-reply-to=\"m1\" from=\"agy x\">hi</cross-session-message>".as_slice()],
    )
    .unwrap();

    assert!(answered_before(dir.path(), CONVERSATION_ID, MESSAGE_ID).unwrap());
}
