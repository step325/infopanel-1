//! One overlapped operation at a time, with its event.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::ptr;
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_IO_PENDING, WAIT_TIMEOUT};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// A time limit for a wait, never the value that means "for ever".
pub(in super::super) fn milliseconds(limit: Duration) -> u32 {
    u32::try_from(limit.as_millis()).map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1))
}

/// The structure Windows writes to while an operation runs. It is on the heap, so moving its
/// owner does not move it.
pub(super) struct Operation {
    overlapped: Box<OVERLAPPED>,
    event: OwnedHandle,
}

// SAFETY: the structure holds numbers and the handle of the event, usable from any thread;
// one owner at a time starts and finishes each operation.
unsafe impl Send for Operation {}

impl Operation {
    pub(super) fn new() -> io::Result<Self> {
        // SAFETY: a manual reset event without attributes nor name.
        let event = unsafe { CreateEventW(ptr::null(), 1, 0, ptr::null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle that nothing else owns.
        let event = unsafe { OwnedHandle::from_raw_handle(event) };
        let mut overlapped = Box::<OVERLAPPED>::default();
        overlapped.hEvent = event.as_raw_handle();
        Ok(Self { overlapped, event })
    }

    pub(super) fn overlapped(&mut self) -> *mut OVERLAPPED {
        &raw mut *self.overlapped
    }

    /// The event, signalled when the operation ends.
    pub(super) fn event(&self) -> RawHandle {
        self.event.as_raw_handle()
    }

    /// Waits for the operation whose start returned `started`; cancels it after `limit`.
    pub(super) fn complete(
        &mut self,
        pipe: RawHandle,
        started: i32,
        limit: Option<Duration>,
    ) -> io::Result<usize> {
        if started == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error().map(i32::cast_unsigned) != Some(ERROR_IO_PENDING) {
                return Err(error);
            }
        }
        if let Some(limit) = limit {
            // SAFETY: the event is open for as long as `self`.
            let waited = unsafe { WaitForSingleObject(self.event(), milliseconds(limit)) };
            if waited == WAIT_TIMEOUT {
                self.cancel(pipe);
                return Err(io::ErrorKind::TimedOut.into());
            }
        }
        self.result(pipe)
    }

    /// Waits for the end of the operation and gives the bytes it moved.
    pub(super) fn result(&mut self, pipe: RawHandle) -> io::Result<usize> {
        let mut moved = 0;
        // SAFETY: the operation was started on `pipe` with this structure; waiting here
        // means Windows no longer uses it, nor the buffer, on return.
        let done = unsafe { GetOverlappedResult(pipe, self.overlapped(), &raw mut moved, 1) };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        usize::try_from(moved).map_err(io::Error::other)
    }

    /// Cancels the operation and waits until Windows has let go of it.
    pub(super) fn cancel(&mut self, pipe: RawHandle) {
        // SAFETY: the operation was started on `pipe` with this structure.
        unsafe { CancelIoEx(pipe, self.overlapped()) };
        // Cancelled or completed meanwhile: either way it is over.
        let _ = self.result(pipe);
    }
}
