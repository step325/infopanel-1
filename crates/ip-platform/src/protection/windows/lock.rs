//! A named mutex of the computer that only administrators and the system open, held
//! while the shared folder is settled.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::time::Duration;

use windows_sys::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateMutexExW, INFINITE, MUTEX_ALL_ACCESS, ReleaseMutex, WaitForSingleObject,
};

use super::create::{attributes, descriptor};

#[cfg(test)]
mod tests;

/// The owner is the administrators, and nobody but them and the system opens it.
const SDDL: &str = "O:BAG:BAD:P(A;;GA;;;BA)(A;;GA;;;SY)";

/// The mutex, given back when dropped, by the thread that took it: it holds a raw
/// pointer, so it cannot leave that thread.
#[derive(Debug)]
pub(in crate::protection) struct Locked {
    handle: OwnedHandle,
    _this_thread: std::marker::PhantomData<*const ()>,
}

impl Locked {
    /// Takes the mutex `name`, waiting up to `wait` for who holds it. One whose holder
    /// ended without giving it back is taken as it is.
    pub(in crate::protection) fn take(name: &str, wait: Duration) -> io::Result<Self> {
        let held = descriptor(SDDL)?;
        let attributes = attributes(&held);
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: attributes whose descriptor is alive in `held`, and a NUL terminated
        // name.
        let made = unsafe { CreateMutexExW(&attributes, name.as_ptr(), 0, MUTEX_ALL_ACCESS) };
        if made.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle that nothing else owns or closes.
        let handle = unsafe { OwnedHandle::from_raw_handle(made) };
        let millis = u32::try_from(wait.as_millis()).unwrap_or(INFINITE - 1);
        // SAFETY: the handle is open for as long as it is borrowed.
        match unsafe { WaitForSingleObject(handle.as_raw_handle(), millis) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Self {
                handle,
                _this_thread: std::marker::PhantomData,
            }),
            _ => Err(io::Error::other(
                "another program is holding the lock of this folder: try again",
            )),
        }
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // SAFETY: an open handle of a mutex that this thread holds.
        unsafe { ReleaseMutex(self.handle.as_raw_handle()) };
    }
}
