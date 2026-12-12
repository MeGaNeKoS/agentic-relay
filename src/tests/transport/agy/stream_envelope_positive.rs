use crate::transport::agy::stream::{envelope_body, take_envelope};

#[test]
fn take_envelope_splits_one_complete_envelope_off_the_buffer() {
    let mut buffer = envelope_body(&serde_json::json!({"update": {}}));
    buffer.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x01]);

    let (flags, payload) = take_envelope(&mut buffer).unwrap();

    assert_eq!(flags, 0);
    assert_eq!(payload, br#"{"update":{}}"#);
    assert_eq!(buffer.len(), 5);
}
