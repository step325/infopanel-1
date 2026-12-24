//! A write with a deadline, on a handle opened for overlapped I/O: past it the
//! write is cancelled and waited for, as `HidStream` of HidSharp does, so that
//! nothing stays queued in the system and the handle serves again.
#![allow(unsafe_code)]

use std::fs::File;
use std::io::{self, Write};
use std::os::windows::io::AsRawHandle;
use std::{mem, ptr};

use windows_sys::Win32::Foundation::{ERROR_IO_PENDING, ERROR_OPERATION_ABORTED};
use windows_sys::Win32::Storage::FileSystem::WriteFile;
use windows_sys::Win32::System::IO::{
    CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
};

use crate::Timeout;

/// One write at a time on `file`, which must have been opened with
/// `FILE_FLAG_OVERLAPPED`: the handle itself says when the write is over.
pub(crate) struct Deadlined<'a> {
    pub file: &'a File,
    pub timeout: Timeout,
}

fn is(error: &io::Error, code: u32) -> bool {
    error.raw_os_error() == Some(code as i32)
}

impl Write for Deadlined<'_> {
    /// The bytes that left; past the deadline with none of them gone, an error
    /// of kind `TimedOut`.
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let handle = self.file.as_raw_handle();
        let length = u32::try_from(data.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
        // SAFETY: a zeroed `OVERLAPPED` is valid: no offset and no event.
        let mut state: OVERLAPPED = unsafe { mem::zeroed() };
        // SAFETY: `data` and `state` outlive the write: once it is under way,
        // this function returns only after the system says it is over.
        let done = unsafe {
            let data = data.as_ptr();
            WriteFile(handle, data, length, ptr::null_mut(), &mut state)
        };
        if done == 0 {
            let error = io::Error::last_os_error();
            if !is(&error, ERROR_IO_PENDING) {
                return Err(error);
            }
        }
        let mut written = 0;
        let wait = self.timeout.as_millis();
        // SAFETY: `state` is that of the write on `handle`.
        if unsafe { GetOverlappedResultEx(handle, &state, &mut written, wait, 0) } != 0 {
            return Ok(written as usize);
        }
        // Late, or failed: cancel what is left of it and wait for the end.
        // SAFETY: the same `handle` and `state`; the last call does not return
        // before the system has let go of `data` and `state`.
        let over = unsafe {
            CancelIoEx(handle, &state);
            GetOverlappedResult(handle, &state, &mut written, 1)
        };
        if over != 0 {
            return Ok(written as usize);
        }
        let error = io::Error::last_os_error();
        match is(&error, ERROR_OPERATION_ABORTED) {
            true if written > 0 => Ok(written as usize),
            true => Err(io::ErrorKind::TimedOut.into()),
            false => Err(error),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
