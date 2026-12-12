use super::super::codex_watch::Holds;

#[test]
fn releasing_a_thread_that_was_never_held_reports_it_free() {
    let holds = Holds::default();

    assert!(holds.release("t9"));
    assert!(!holds.is_held("t9"));
}
