use crate::bridge::local_clock::local_hhmm;

#[cfg(windows)]
#[test]
fn epoch_seconds_format_as_local_hh_mm() {
    let time = local_hhmm(1_800_000_000).unwrap();

    assert_eq!(time.len(), 5);
    assert_eq!(&time[2..3], ":");
    let hour: u32 = time[..2].parse().unwrap();
    let minute: u32 = time[3..].parse().unwrap();
    assert!(hour < 24 && minute < 60, "{time}");
}
