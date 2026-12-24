//! Controls of an open handle.
#![allow(unsafe_code)]

use std::fs::File;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::ptr;

use windows_sys::Win32::System::IO::DeviceIoControl;

use crate::ScsiDescriptor;
use crate::wire::{parse_descriptor, storage_query};

const QUERY_PROPERTY: u32 = 0x2d_1400;
const DESCRIPTOR: usize = 1024;
const DEVICE_NUMBER: u32 = 0x2d_1080;

/// `DeviceIoControl` on a handle opened without overlapped I/O.
///
/// # Safety
///
/// If `input` holds pointers that the driver of `code` follows, each must be to
/// memory alive for the whole call, of the length `input` says, and writable if
/// the driver writes there.
pub(crate) unsafe fn io_control(
    file: &File,
    code: u32,
    input: &[u8],
    output: &mut [u8],
) -> io::Result<()> {
    let mut returned = 0;
    // SAFETY: both buffers are slices, passed with their own lengths; the handle
    // is that of `file`, open for the whole call, which is synchronous. What
    // `input` points to is the duty of the caller.
    let done = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            code,
            input.as_ptr().cast(),
            input.len() as u32,
            output.as_mut_ptr().cast(),
            output.len() as u32,
            &mut returned,
            ptr::null_mut(),
        )
    };
    match done {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// The strings of the storage device behind the handle.
pub(crate) fn storage_descriptor(file: &File) -> io::Result<ScsiDescriptor> {
    let mut reply = [0; DESCRIPTOR];
    // SAFETY: the query holds no pointer.
    unsafe { io_control(file, QUERY_PROPERTY, &storage_query(), &mut reply)? };
    Ok(parse_descriptor(&reply))
}

/// The N of the `PhysicalDriveN` behind the handle: the second field of
/// `STORAGE_DEVICE_NUMBER`.
pub(crate) fn drive_number(file: &File) -> io::Result<u32> {
    let mut reply = [0; 12];
    // SAFETY: this control takes no input, so no pointer.
    unsafe { io_control(file, DEVICE_NUMBER, &[], &mut reply)? };
    Ok(u32::from_le_bytes([reply[4], reply[5], reply[6], reply[7]]))
}
