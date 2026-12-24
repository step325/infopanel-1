//! The elevation of the token of this process.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::PlatformError;
use crate::error::system;

pub(super) fn is_elevated() -> Result<bool, PlatformError> {
    let failed = || system("read the privileges")(io::Error::last_os_error());
    let mut token = ptr::null_mut();
    // SAFETY: the pseudo handle of this process, and `token` receives the new handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(failed());
    }
    // SAFETY: a new handle that nothing else owns or closes.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let length = size_of::<TOKEN_ELEVATION>() as u32;
    let mut written = 0;
    // SAFETY: `elevation` is the structure of this class and `length` is its size.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenElevation,
            (&raw mut elevation).cast(),
            length,
            &mut written,
        )
    };
    if read == 0 {
        return Err(failed());
    }
    Ok(elevation.TokenIsElevated != 0)
}
