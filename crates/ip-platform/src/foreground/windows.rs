//! The program of the window in front (`ForegroundWindowHelper.cs`) and the processes
//! that run.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::process_name;
use crate::from_wide;

/// The longest path of Windows.
const LONGEST_PATH: usize = 32_767;

/// The path of the executable of a process, with the least rights, which those of a
/// program with more rights than this one also grant.
fn image_path(process: u32) -> Option<String> {
    // SAFETY: a null handle is a failure; a new one is owned by nothing else.
    let handle = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        OwnedHandle::from_raw_handle(handle)
    };
    let mut buffer = vec![0_u16; LONGEST_PATH];
    let mut length = LONGEST_PATH as u32;
    // SAFETY: `length` is the size of `buffer` and receives that of the path.
    let read = unsafe {
        QueryFullProcessImageNameW(
            handle.as_raw_handle(),
            PROCESS_NAME_WIN32,
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    (read != 0).then(|| from_wide(&buffer))
}

/// `Process.ProcessName`: the file name without `.exe`.
fn short_name(file: &str) -> String {
    let end = file.len().saturating_sub(4);
    let exe = file
        .get(end..)
        .is_some_and(|e| e.eq_ignore_ascii_case(".exe"));
    file[..if exe { end } else { file.len() }].to_owned()
}

/// Every process but the idle one, with its number and name.
fn processes() -> Vec<(u32, String)> {
    // SAFETY: a new handle that nothing else owns, unless it is the invalid one.
    let snapshot = unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        OwnedHandle::from_raw_handle(handle)
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = Vec::new();
    // SAFETY: an open snapshot and a structure that says its size.
    let mut more = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
    while more != 0 {
        if entry.th32ProcessID != 0 {
            let name = short_name(&from_wide(&entry.szExeFile));
            found.push((entry.th32ProcessID, name));
        }
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    found
}

fn name_of(process: u32) -> Option<String> {
    if let Some(path) = image_path(process) {
        return Some(process_name(&path).to_owned());
    }
    let found = processes().into_iter().find(|(id, _)| *id == process);
    found.map(|(_, name)| name)
}

pub(super) fn foreground() -> Option<String> {
    let mut process = 0;
    // SAFETY: a window that is gone by the second call gives no number.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        GetWindowThreadProcessId(window, &mut process);
    }
    if process == 0 {
        return None;
    }
    name_of(process)
}

pub(super) fn running() -> Vec<String> {
    let own = std::process::id();
    let others = processes().into_iter().filter(|(id, _)| *id != own);
    others.map(|(_, name)| name).collect()
}
