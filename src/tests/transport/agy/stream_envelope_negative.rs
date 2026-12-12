use crate::transport::agy::stream::take_envelope;

#[test]
fn take_envelope_waits_for_the_rest_of_a_partial_envelope() {
    let mut buffer = vec![0x00, 0x00, 0x00, 0x00, 0x08, b'{', b'"'];

    assert!(take_envelope(&mut buffer).is_none());
    assert_eq!(buffer.len(), 7);
}
