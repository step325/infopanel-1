//! The uninstall entry of PawnIO in the registry.

use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY, RegGetValueW,
};

use super::Status;

const KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO";
const VALUE: &str = "DisplayVersion";

/// The driver on this PC, read from the 64 bit view as the 64 bit C# program does.
pub fn detect() -> Status {
    let value = read_string(HKEY_LOCAL_MACHINE, KEY, VALUE);
    Status::from_display_version(value.as_deref())
}

/// A text value of the registry; `None` if it is missing or is not text.
fn read_string(root: HKEY, key: &str, value: &str) -> Option<String> {
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let (key, value) = (wide(key), wide(value));
    // Far longer than any version.
    let mut buffer = [0_u16; 256];
    let mut bytes = u32::try_from(size_of_val(&buffer)).ok()?;
    // SAFETY: `key` and `value` are NUL terminated, `buffer` is writable and `bytes` is its
    // size in bytes, which the call does not exceed; no type is asked back.
    let result = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
            ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &raw mut bytes,
        )
    };
    if result != ERROR_SUCCESS {
        return None;
    }
    let text = buffer.split(|unit| *unit == 0).next()?;
    Some(String::from_utf16_lossy(text))
}
