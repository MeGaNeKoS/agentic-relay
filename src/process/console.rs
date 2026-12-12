use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FindCloseChangeNotification, FindFirstChangeNotificationW,
    FindNextChangeNotification,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW, WaitForMultipleObjects,
};

use super::windows::{OwnedHandle, WatchedProcess};

pub struct ConsoleProcess {
    pub pid: u32,
    pub process: WatchedProcess,
}

/// The new console supplies the standard handles: none are inherited and no
/// `STARTF_USESTDHANDLES` is set, so a terminal program started here gets a real terminal.
pub fn spawn_in_new_console(command_line: &str, environment: &[u16]) -> Result<ConsoleProcess> {
    let mut command_line: Vec<u16> = std::ffi::OsStr::new(command_line).encode_wide().chain([0]).collect();
    // SAFETY: both structs are plain data, so all-zero is valid before `cb` is set.
    let mut startup: STARTUPINFOW = unsafe { std::mem::zeroed() };
    startup.cb = size_of::<STARTUPINFOW>() as u32;
    let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    let created = unsafe {
        CreateProcessW(
            null(),
            command_line.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_NEW_CONSOLE | CREATE_UNICODE_ENVIRONMENT,
            environment.as_ptr().cast(),
            null(),
            &startup,
            &mut info,
        )
    };
    if created == 0 {
        bail!("CreateProcessW failed with Windows error {}", unsafe { GetLastError() });
    }
    unsafe { CloseHandle(info.hThread) };
    Ok(ConsoleProcess { pid: info.dwProcessId, process: WatchedProcess::from_handle(OwnedHandle(info.hProcess)) })
}

struct DirChanges(HANDLE);

impl DirChanges {
    fn open(dir: &Path) -> Result<Self> {
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
        let filter = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_LAST_WRITE;
        let handle = unsafe { FindFirstChangeNotificationW(wide.as_ptr(), 0, filter) };
        if handle == INVALID_HANDLE_VALUE {
            bail!("watching {} failed with Windows error {}", dir.display(), unsafe { GetLastError() });
        }
        Ok(Self(handle))
    }
}

impl Drop for DirChanges {
    fn drop(&mut self) {
        unsafe { FindCloseChangeNotification(self.0) };
    }
}

enum Woke {
    Changed,
    ProcessExited,
    TimedOut,
}

fn wait_for(changes: &DirChanges, process: &WatchedProcess, timeout: Duration) -> Result<Woke> {
    let handles = [changes.0, process.raw()];
    let millis = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX - 1);
    let woke = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, millis) };
    match woke {
        w if w == WAIT_OBJECT_0 => {
            if unsafe { FindNextChangeNotification(changes.0) } == 0 {
                bail!("FindNextChangeNotification failed with Windows error {}", unsafe { GetLastError() });
            }
            Ok(Woke::Changed)
        }
        w if w == WAIT_OBJECT_0 + 1 => Ok(Woke::ProcessExited),
        WAIT_TIMEOUT => Ok(Woke::TimedOut),
        _ => bail!("WaitForMultipleObjects failed with Windows error {}", unsafe { GetLastError() }),
    }
}

/// Runs `check` once the watch on `dir` is armed and again after every change in `dir`,
/// until it yields a value, `process` exits, or `timeout` passes. Both of the last two are errors.
pub fn wait_until<T>(dir: &Path, process: &WatchedProcess, timeout: Duration, mut check: impl FnMut() -> Result<Option<T>>) -> Result<T> {
    let deadline = Instant::now() + timeout;
    let changes = DirChanges::open(dir)?;
    loop {
        if let Some(value) = check()? {
            return Ok(value);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        match wait_for(&changes, process, remaining)? {
            Woke::Changed => {}
            Woke::ProcessExited => {
                if let Some(value) = check()? {
                    return Ok(value);
                }
                bail!("the process exited before the awaited change");
            }
            Woke::TimedOut => bail!("no awaited change within {} s", timeout.as_secs()),
        }
    }
}

#[cfg(test)]
#[path = "../tests/process/console/mod.rs"]
mod tests;
