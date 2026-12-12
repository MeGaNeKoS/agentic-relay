use crate::transport::agy::executions::last_step_index;

#[test]
fn last_step_index_reads_field_three_past_other_fields() {
    let data = [0x08, 0x01, 0x12, 0x02, b'o', b'k', 0x18, 0x05, 0x48, 0x07];

    assert_eq!(last_step_index(&data).unwrap(), Some(5));
}
