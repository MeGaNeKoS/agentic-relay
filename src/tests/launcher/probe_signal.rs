use super::*;

#[test]
fn probe_killed_by_signal_is_an_error() {
    assert!(judge_probe(None, "").is_err());
}
