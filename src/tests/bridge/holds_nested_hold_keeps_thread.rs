use super::super::codex_watch::Holds;

#[test]
fn the_thread_stays_held_until_its_last_hold_is_released() {
    let holds = Holds::default();
    holds.hold("t1");
    holds.hold("t1");

    assert!(!holds.release("t1"));
    assert!(holds.is_held("t1"));
    assert!(holds.release("t1"));
    assert!(!holds.is_held("t1"));
}
