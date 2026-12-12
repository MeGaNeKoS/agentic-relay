use super::*;

#[test]
fn probe_exit_zero_is_accepted() {
    assert!(judge_probe(Some(0), "").is_ok());
}
