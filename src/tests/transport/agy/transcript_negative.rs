use crate::transport::agy::transcript::read;

#[test]
fn read_fails_on_a_malformed_line_instead_of_skipping_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("transcript.jsonl");
    std::fs::write(
        &path,
        "{\"step_index\":1,\"source\":\"MODEL\",\"type\":\"PLANNER_RESPONSE\",\"content\":\"ok\"}\nnot json\n",
    )
    .unwrap();

    let err = read(&path).unwrap_err();

    assert!(format!("{err:#}").contains("line 2"), "{err:#}");
}
