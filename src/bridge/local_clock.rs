#[cfg(windows)]
pub fn local_hhmm(epoch_seconds: i64) -> Option<String> {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

    const SECONDS_FROM_1601_TO_1970: i64 = 11_644_473_600;
    const HUNDRED_NANOSECONDS_PER_SECOND: i64 = 10_000_000;

    let ticks = epoch_seconds.checked_add(SECONDS_FROM_1601_TO_1970)?.checked_mul(HUNDRED_NANOSECONDS_PER_SECOND)?;
    let ticks = u64::try_from(ticks).ok()?;
    let filetime = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    if unsafe { FileTimeToSystemTime(&filetime, &mut utc) } == 0 {
        return None;
    }
    if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) } == 0 {
        return None;
    }
    Some(format!("{:02}:{:02}", local.wHour, local.wMinute))
}

#[cfg(not(windows))]
pub fn local_hhmm(_epoch_seconds: i64) -> Option<String> {
    None
}

#[cfg(test)]
#[path = "../tests/local_clock/mod.rs"]
mod tests;
