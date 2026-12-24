//! The file and the start of a process. The least rights are asked, which a program with
//! more rights than this one grants too.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::time::{Duration, SystemTime};

use windows_sys::Win32::Foundation::{FILETIME, STILL_ACTIVE};
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};

use crate::from_wide;

/// The longest path of Windows.
const LONGEST_PATH: usize = 32_767;
/// A `FILETIME` counts tenths of a microsecond from 1601; this many lie before 1970.
const BEFORE_1970: u64 = 116_444_736_000_000_000;

/// The process `number`, held open to be asked about.
pub(crate) fn opened(number: u32) -> Option<OwnedHandle> {
    // SAFETY: takes no pointer; a failure gives a null handle.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, number) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: a new handle that nothing else owns or closes.
    Some(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// The path of the executable of an open process.
pub(crate) fn image(process: &OwnedHandle) -> Option<String> {
    let mut buffer = vec![0_u16; LONGEST_PATH];
    let mut length = LONGEST_PATH as u32;
    // SAFETY: `length` is the size of `buffer` and receives that of the path.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process.as_raw_handle(),
            PROCESS_NAME_WIN32,
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    (read != 0).then(|| from_wide(&buffer))
}

/// When an open process started; `None` if it has ended.
fn started(process: &OwnedHandle) -> Option<SystemTime> {
    let mut code = 0;
    // SAFETY: an open handle and a place for the code.
    let asked = unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) };
    if asked == 0 || code != STILL_ACTIVE.cast_unsigned() {
        return None;
    }
    let none = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let [mut created, mut ended, mut kernel, mut user] = [none; 4];
    // SAFETY: an open handle and a place for each of the four times.
    let read = unsafe {
        GetProcessTimes(
            process.as_raw_handle(),
            &mut created,
            &mut ended,
            &mut kernel,
            &mut user,
        )
    };
    if read == 0 {
        return None;
    }
    let ticks = u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime);
    let since = ticks.checked_sub(BEFORE_1970)?;
    let since = Duration::new(since / 10_000_000, (since % 10_000_000) as u32 * 100);
    Some(SystemTime::UNIX_EPOCH + since)
}

pub(super) fn facts(number: u32) -> Option<(String, SystemTime)> {
    let process = opened(number)?;
    Some((image(&process)?, started(&process)?))
}
