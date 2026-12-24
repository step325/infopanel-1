//! The process of another run of this program that does not answer, and the question to
//! the user about it (`App.xaml.cs:270-306`).

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONQUESTION, MB_YESNO, MessageBoxW};

use super::wide;
use crate::takeover::same_program;

/// The longest path of Windows.
const PATH_LENGTH: u32 = 32_768;
/// For an ended process to be gone, as the original waits (`App.xaml.cs:295`).
const END_WAIT_MILLIS: u32 = 5000;

/// The file of the program the process runs.
fn image(process: &OwnedHandle) -> Option<String> {
    let mut path = vec![0_u16; PATH_LENGTH as usize];
    let mut length = PATH_LENGTH;
    // SAFETY: an open handle, and a buffer as long as `length` says.
    let read = unsafe {
        QueryFullProcessImageNameW(process.as_raw_handle(), 0, path.as_mut_ptr(), &mut length)
    };
    let length = usize::try_from(length).ok()?;
    (read != 0).then(|| String::from_utf16_lossy(&path[..length.min(path.len())]))
}

/// Holds the process `number` open, if it is another one of this program.
pub(in crate::system) fn find(number: u32) -> Option<OwnedHandle> {
    if number == std::process::id() {
        return None;
    }
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE;
    // SAFETY: takes no pointer; a failure gives a null handle.
    let handle = unsafe { OpenProcess(rights, 0, number) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: a new handle that nothing else owns or closes.
    let process = unsafe { OwnedHandle::from_raw_handle(handle) };
    let own = std::env::current_exe().ok()?;
    same_program(&image(&process)?, &own.to_string_lossy()).then_some(process)
}

/// The question of the original, about the one process that holds the data folder.
pub(in crate::system) fn ask(number: u32) -> bool {
    let text = wide(&format!(
        "InfoPanel is already running (process {number}) and does not answer.\n\n\
         This may be from a previous crash or hung process.\n\n\
         Would you like to end the other instance and continue?"
    ));
    let title = wide("InfoPanel Already Running");
    // SAFETY: both texts end with a zero and live until the box is closed.
    let answer = unsafe {
        MessageBoxW(
            ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        )
    };
    answer == IDYES
}

/// Ends the process and waits for it; `true` if it is gone, however it went.
pub(in crate::system) fn end(process: &OwnedHandle) -> bool {
    // What it answers does not count: it is refused on a process that has ended by
    // itself while the question was on the screen. Only the wait tells.
    // SAFETY: an open handle with the right to end its process.
    unsafe { TerminateProcess(process.as_raw_handle(), 1) };
    // SAFETY: an open handle with the right to wait for its process.
    let gone = unsafe { WaitForSingleObject(process.as_raw_handle(), END_WAIT_MILLIS) };
    gone == WAIT_OBJECT_0
}

#[cfg(test)]
mod tests {
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use std::process::{Child, Command, Stdio};

    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};

    use super::{end, find};

    /// Runs only as the other process of the test below, which ends it.
    #[test]
    #[ignore = "a process for another test to end"]
    fn sleeps_until_ended() {
        std::thread::sleep(std::time::Duration::from_secs(30));
    }

    /// Another process of this program, asleep.
    fn other() -> Child {
        let Ok(own) = std::env::current_exe() else {
            unreachable!("the test has a file");
        };
        let child = Command::new(own)
            .args(["sleeps_until_ended", "--ignored"])
            .stdout(Stdio::null())
            .spawn();
        let Ok(child) = child else {
            unreachable!("the test can be run again");
        };
        child
    }

    #[test]
    fn another_process_of_this_program_is_found_and_ended_but_not_this_one() {
        assert!(find(std::process::id()).is_none());
        let mut child = other();
        let Some(found) = find(child.id()) else {
            unreachable!("another process of this program");
        };
        assert!(end(&found));
        assert!(child.wait().is_ok_and(|status| !status.success()));
    }

    /// While the question is on the screen the other program may end by itself, and then
    /// Windows refuses to terminate it (access denied). Wine does not refuse, so the
    /// refusal is also had from a handle without that right. To be tried on Windows.
    #[test]
    fn a_process_that_is_gone_counts_as_ended_even_if_terminating_it_is_refused() {
        let mut child = other();
        let Some(found) = find(child.id()) else {
            unreachable!("another process of this program");
        };
        // SAFETY: takes no pointer; a failure gives a null handle.
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, child.id()) };
        assert!(!handle.is_null());
        // SAFETY: a new handle that nothing else owns or closes.
        let only_waits = unsafe { OwnedHandle::from_raw_handle(handle) };
        assert!(child.kill().and_then(|()| child.wait()).is_ok());
        assert!(end(&found));
        assert!(end(&only_waits));
    }
}
