use super::*;

#[test]
fn agy_conversation_is_collected_as_a_candidate() {
    let candidates = collect_candidates(None, None, CONFIG_DIR, None, Some("cid".into())).unwrap();
    assert_eq!(candidates, vec![Candidate::Agy { conversation_id: "cid".into() }]);
}
