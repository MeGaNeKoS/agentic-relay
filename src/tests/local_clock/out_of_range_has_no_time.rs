use crate::bridge::local_clock::local_hhmm;

#[test]
fn timestamp_beyond_the_calendar_has_no_time() {
    assert_eq!(local_hhmm(i64::MAX), None);
}
