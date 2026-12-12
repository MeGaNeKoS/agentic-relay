use crate::transport::agy::executions::last_step_index;

#[test]
fn last_step_index_fails_on_truncated_data() {
    let truncated = [0x12, 0x05, b'a'];

    assert!(last_step_index(&truncated).is_err());
}

#[test]
fn last_step_index_fails_on_an_unsupported_wire_type() {
    let group_start = [0x0b];

    assert!(last_step_index(&group_start).is_err());
}
