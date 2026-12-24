//! What Windows tells of itself and of the user, none of it from the environment.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::SystemInformation::{
    GetSystemDirectoryW, GetSystemInfo, GetWindowsDirectoryW, PROCESSOR_ARCHITECTURE_AMD64,
    PROCESSOR_ARCHITECTURE_ARM64, PROCESSOR_ARCHITECTURE_INTEL, SYSTEM_INFO,
};
use windows_sys::Win32::System::WindowsProgramming::{GetComputerNameW, GetUserNameW};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_Profile, FOLDERID_ProgramData, FOLDERID_ProgramFiles,
    FOLDERID_ProgramFilesCommon, FOLDERID_ProgramFilesX64, FOLDERID_ProgramFilesX86,
    FOLDERID_Public, FOLDERID_RoamingAppData, KF_FLAG_DONT_VERIFY,
};

use crate::environment::rebuild::{Folder, Machine};
use crate::known::known_folder;

/// Room for a path or a name: a longer one is taken as not told.
const ROOM: usize = 1024;

/// A folder of Windows, from a function that writes it and gives its length.
fn directory(ask: unsafe extern "system" fn(*mut u16, u32) -> u32) -> Option<PathBuf> {
    let mut buffer = [0_u16; ROOM];
    // SAFETY: a buffer of the length told.
    let length = unsafe { ask(buffer.as_mut_ptr(), ROOM as u32) } as usize;
    // With too little room the length wanted is given.
    let written = buffer
        .get(..length)
        .filter(|_| length > 0 && length < ROOM)?;
    Some(OsString::from_wide(written).into())
}

/// A name, from a function that writes it with its NUL.
fn name_of(ask: unsafe extern "system" fn(*mut u16, *mut u32) -> i32) -> Option<OsString> {
    let mut buffer = [0_u16; ROOM];
    let mut room = ROOM as u32;
    // SAFETY: a buffer of the length told, and its length.
    if unsafe { ask(buffer.as_mut_ptr(), &mut room) } == 0 {
        return None;
    }
    let length = buffer.iter().position(|&unit| unit == 0)?;
    (length > 0).then(|| OsString::from_wide(&buffer[..length]))
}

fn processor() -> SYSTEM_INFO {
    let mut info = std::mem::MaybeUninit::<SYSTEM_INFO>::zeroed();
    // SAFETY: a place of the size of the structure, which is all numbers and pointers,
    // valid when zero, and then filled by the call.
    unsafe {
        GetSystemInfo(info.as_mut_ptr());
        info.assume_init()
    }
}

/// This computer and its user.
pub(super) struct System;

impl Machine for System {
    /// Asked to `ntdll`, which the loader takes from Windows alone.
    fn under_wine(&self) -> bool {
        let name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
        // SAFETY: a NUL terminated name of a library that every process has loaded.
        let ntdll = unsafe { GetModuleHandleW(name.as_ptr()) };
        // SAFETY: the handle of a loaded library and a NUL terminated name.
        !ntdll.is_null()
            && unsafe { GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()) }.is_some()
    }

    fn folder(&self, folder: Folder) -> Option<PathBuf> {
        let id = match folder {
            Folder::Windows => return directory(GetWindowsDirectoryW),
            Folder::System => return directory(GetSystemDirectoryW),
            Folder::ProgramData => &FOLDERID_ProgramData,
            Folder::Public => &FOLDERID_Public,
            Folder::ProgramFiles => &FOLDERID_ProgramFiles,
            Folder::ProgramFilesX86 => &FOLDERID_ProgramFilesX86,
            Folder::ProgramFilesX64 => &FOLDERID_ProgramFilesX64,
            Folder::CommonProgramFiles => &FOLDERID_ProgramFilesCommon,
            Folder::Profile => &FOLDERID_Profile,
            Folder::RoamingAppData => &FOLDERID_RoamingAppData,
            Folder::LocalAppData => &FOLDERID_LocalAppData,
        };
        // A folder that is not there yet is told as well.
        known_folder(id, KF_FLAG_DONT_VERIFY as u32)
    }

    fn user_name(&self) -> Option<OsString> {
        name_of(GetUserNameW)
    }

    fn computer_name(&self) -> Option<OsString> {
        name_of(GetComputerNameW)
    }

    fn processors(&self) -> u32 {
        processor().dwNumberOfProcessors
    }

    fn architecture(&self) -> Option<&'static str> {
        // SAFETY: the two numbers are the member of the union that Windows fills.
        match unsafe { processor().Anonymous.Anonymous.wProcessorArchitecture } {
            PROCESSOR_ARCHITECTURE_AMD64 => Some("AMD64"),
            PROCESSOR_ARCHITECTURE_ARM64 => Some("ARM64"),
            PROCESSOR_ARCHITECTURE_INTEL => Some("x86"),
            _ => None,
        }
    }
}
