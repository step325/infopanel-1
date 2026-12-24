//! The variables of the process and the system they are rebuilt from, on Windows.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::ptr;

use windows_sys::Win32::System::Environment::{
    FreeEnvironmentStringsW, GetEnvironmentStringsW, SetEnvironmentVariableW,
};

use super::entries::split;
use super::rebuild::{Block, replace};
use crate::PlatformError;
use crate::known::units;

mod machine;

/// The most units a name or a value may have for the C runtime (`_MAX_ENV`).
const RUNTIME_MOST: usize = 32_767;

unsafe extern "C" {
    /// Sets or, with an empty value, removes a variable in the copy of the C runtime
    /// and in that of Windows.
    fn _wputenv_s(name: *const u16, value: *const u16) -> i32;
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// The C runtime keeps a copy of its own, which the libraries in this process read. It
/// ends the process on a name with a `=` or on a text too long: those are not given.
fn in_the_runtime(name: &[u16], value: &[u16]) -> bool {
    let fits = name.len() < RUNTIME_MOST && value.len() < RUNTIME_MOST;
    fits && !name.contains(&u16::from(b'='))
}

/// Sets or removes a variable; only Windows' answer is given back.
fn write(name: &OsStr, value: Option<&OsStr>) -> io::Result<()> {
    let name = wide(name);
    let value = value.map(wide);
    let text = value.as_deref().unwrap_or(&[0]);
    if in_the_runtime(&name, text) {
        // SAFETY: two NUL terminated strings within the lengths the runtime takes. No
        // other thread reads the environment: `harden_environment` is called before any.
        unsafe { _wputenv_s(name.as_ptr(), text.as_ptr()) };
    }
    let pointer = value.as_ref().map_or(ptr::null(), |value| value.as_ptr());
    // SAFETY: a NUL terminated name and a NUL terminated value or null.
    if unsafe { SetEnvironmentVariableW(name.as_ptr(), pointer) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

struct Process;

impl Block for Process {
    fn entries(&self) -> io::Result<Vec<(OsString, OsString)>> {
        // SAFETY: gives a copy of the block, freed below.
        let block = unsafe { GetEnvironmentStringsW() };
        if block.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut length = 0;
        // SAFETY: NUL terminated strings one after the other, ended by an empty one:
        // none is read past it.
        while unsafe { *block.add(length) } != 0 {
            // SAFETY: the start of one of those strings.
            length += unsafe { units(block.add(length)) }.len() + 1;
        }
        // SAFETY: `length` units were just walked.
        let all = unsafe { std::slice::from_raw_parts(block, length) };
        let owned = |(name, value)| (OsString::from_wide(name), OsString::from_wide(value));
        let found = split(all).map(owned).collect();
        // SAFETY: the block given above, freed once; `found` owns its strings.
        unsafe { FreeEnvironmentStringsW(block) };
        Ok(found)
    }

    fn remove(&mut self, name: &OsStr) {
        // Whether it went is told by reading again.
        let _ = write(name, None);
    }

    fn set(&mut self, name: &str, value: &OsStr) -> io::Result<()> {
        write(OsStr::new(name), Some(value))
    }
}

/// Replaces the environment of this process.
pub(super) fn harden() -> Result<(), PlatformError> {
    replace(&mut Process, &machine::System)
}
