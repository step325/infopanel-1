//! The access list of the pipe: the user running the program and nobody else. The list a
//! pipe gets by default also lets everyone open it for reading, which would be enough to
//! take the only instance before the host.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// The text for Windows, ending with a zero.
pub(super) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A security descriptor that Windows allocated.
pub(super) struct Security(PSECURITY_DESCRIPTOR);

impl Security {
    /// Everything allowed to the current user, nothing to anyone else.
    pub(super) fn current_user() -> io::Result<Self> {
        let text = wide(&format!("D:P(A;;GA;;;{})", user_sid()?));
        let mut descriptor = ptr::null_mut();
        // SAFETY: `text` ends with a zero; the descriptor is freed by `drop`.
        let converted = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                text.as_ptr(),
                SDDL_REVISION_1,
                &raw mut descriptor,
                ptr::null_mut(),
            )
        };
        if converted == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(descriptor))
    }

    /// The attributes to create an object with; valid while `self` lives.
    pub(super) fn attributes(&self) -> io::Result<SECURITY_ATTRIBUTES> {
        let length = size_of::<SECURITY_ATTRIBUTES>();
        Ok(SECURITY_ATTRIBUTES {
            nLength: u32::try_from(length).map_err(io::Error::other)?,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        })
    }
}

impl Drop for Security {
    fn drop(&mut self) {
        // SAFETY: allocated by the conversion above, and freed only here.
        unsafe { LocalFree(self.0) };
    }
}

/// The security identifier of the user of this process, as `S-1-...`.
fn user_sid() -> io::Result<String> {
    let mut token = ptr::null_mut();
    // SAFETY: the pseudo handle of this process and a place for the token.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new handle that nothing else owns.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    // Room for the structure and the identifier it points to, aligned for the structure.
    let mut buffer = [0_u64; 32];
    let size = u32::try_from(size_of_val(&buffer)).map_err(io::Error::other)?;
    let mut used = 0;
    // SAFETY: `buffer` is writable for `size` bytes.
    let read = unsafe {
        let target = buffer.as_mut_ptr().cast();
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            target,
            size,
            &raw mut used,
        )
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut text = ptr::null_mut();
    // SAFETY: the call above filled a TOKEN_USER at the start of `buffer`, whose identifier
    // points inside `buffer`, still alive.
    let converted = unsafe {
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        ConvertSidToStringSidW(user.User.Sid, &raw mut text)
    };
    if converted == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a text ending with a zero, read up to it and then freed.
    let sid = unsafe {
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        sid
    };
    Ok(sid)
}
