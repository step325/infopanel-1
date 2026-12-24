//! A folder as the shell knows it, whatever the variables say, and the strings the
//! system gives.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr;

use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;
use windows_sys::core::GUID;

/// Memory that the shell allocated for COM.
struct TaskMemory(*mut u16);

impl Drop for TaskMemory {
    fn drop(&mut self) {
        // SAFETY: allocated by the shell for COM, freed once; null is ignored.
        unsafe { CoTaskMemFree(self.0.cast()) };
    }
}

/// The units of a string, without its NUL.
///
/// # Safety
/// `text` points to a NUL terminated string that lives as long as the result is used.
pub(crate) unsafe fn units<'a>(text: *const u16) -> &'a [u16] {
    // SAFETY: by the contract above no unit past the NUL is read.
    let length = (0..).take_while(|&at| unsafe { *text.add(at) } != 0);
    // SAFETY: `length` units were just read.
    unsafe { std::slice::from_raw_parts(text, length.count()) }
}

/// The folder `id` of the user of this process; `flags` are those of
/// `SHGetKnownFolderPath`.
pub(crate) fn known_folder(id: &GUID, flags: u32) -> Option<PathBuf> {
    let mut written = ptr::null_mut();
    // SAFETY: a folder, flags, the user of this process, and a place for the path.
    let done = unsafe { SHGetKnownFolderPath(id, flags, ptr::null_mut(), &mut written) };
    // It is to be freed also when the call fails.
    let _owned = TaskMemory(written);
    if done < 0 || written.is_null() {
        return None;
    }
    // SAFETY: a NUL terminated path, alive while `_owned` is.
    Some(OsString::from_wide(unsafe { units(written) }).into())
}
