//! `ShellExecuteExW`, as `Process.Start` with `UseShellExecute`.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::thread;

use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::OpenTarget;
use crate::PlatformError;
use crate::error::system;

fn execute(file: &[u16]) -> io::Result<()> {
    let mut asked = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // The thread ends right after: the work must be done on return.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: file.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    let mode = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
    // SAFETY: COM, which some handlers of files use, is initialized for this new thread
    // and closed after; `asked` points to `file`, NUL terminated, which outlives it.
    unsafe {
        let com = CoInitializeEx(ptr::null(), mode);
        let done = ShellExecuteExW(&mut asked) != 0;
        let error = io::Error::last_os_error();
        if com >= 0 {
            CoUninitialize();
        }
        if done { Ok(()) } else { Err(error) }
    }
}

pub(super) fn open(target: &OpenTarget) -> Result<(), PlatformError> {
    let text: &OsStr = match target {
        OpenTarget::Address(address) => OsStr::new(address),
        OpenTarget::Folder(path) | OpenTarget::File(path) => path.as_os_str(),
    };
    let file: Vec<u16> = text.encode_wide().chain([0]).collect();
    let done = thread::scope(|scope| scope.spawn(|| execute(&file)).join());
    match done {
        Ok(done) => done.map_err(system("open with the associated program")),
        Err(_) => Err(PlatformError::Thread("of the shell crashed")),
    }
}
