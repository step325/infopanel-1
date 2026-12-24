//! The elevation and the user of the token of this process.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_USER, TokenElevation, TokenUser,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::PlatformError;
use crate::error::system;
use crate::protection::sid_text;

/// Room for the user of a token: its structure and the longest identifier, aligned.
const USER_ROOM: usize = 32;

fn failed() -> PlatformError {
    system("read the privileges")(io::Error::last_os_error())
}

fn own_token() -> Result<OwnedHandle, PlatformError> {
    let mut token = ptr::null_mut();
    // SAFETY: the pseudo handle of this process, and `token` receives the new handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(failed());
    }
    // SAFETY: a new handle that nothing else owns or closes.
    Ok(unsafe { OwnedHandle::from_raw_handle(token) })
}

pub(super) fn user_sid() -> Result<String, PlatformError> {
    let token = own_token()?;
    let mut room = [0_u64; USER_ROOM];
    let length = size_of_val(&room) as u32;
    let mut written = 0;
    // SAFETY: `room` holds `length` bytes, aligned for the structure of this class.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            room.as_mut_ptr().cast(),
            length,
            &mut written,
        )
    };
    if read == 0 {
        return Err(failed());
    }
    // SAFETY: the call succeeded, so `room` begins with a `TOKEN_USER`.
    let user = unsafe { &*room.as_ptr().cast::<TOKEN_USER>() };
    // SAFETY: the identifier the system wrote in `room`, which is alive.
    unsafe { sid_text(user.User.Sid) }.map_err(system("read the user"))
}

pub(super) fn is_elevated() -> Result<bool, PlatformError> {
    let token = own_token()?;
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
