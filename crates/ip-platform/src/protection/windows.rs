//! What Windows tells the judgement: paths, disks, the program folders, what a folder
//! holds, attributes and permissions. What cannot be read is told as `None`.

use std::ffi::{OsString, c_void};
use std::fs;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::ptr;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;
use windows_sys::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX64, SHGetKnownFolderPath,
};
use windows_sys::core::GUID;

use super::{Disk, Element, MAX_ENTRIES, Security, local_path};
use crate::PlatformError;
use crate::error::system;

mod acl;
#[cfg(test)]
mod system_tests;
#[cfg(test)]
mod tests;

/// Memory that the system allocated with `LocalAlloc`.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: allocated by the system with `LocalAlloc`, freed once; null is ignored.
        unsafe { LocalFree(self.0) };
    }
}

/// Memory that the shell allocated for COM.
struct TaskMemory(*mut u16);

impl Drop for TaskMemory {
    fn drop(&mut self) {
        // SAFETY: allocated by the shell for COM, freed once; null is ignored.
        unsafe { CoTaskMemFree(self.0.cast()) };
    }
}

/// The units of a string, without its NUL.
///
/// # Safety
/// `text` points to a NUL terminated string that lives as long as the result is used.
unsafe fn units<'a>(text: *const u16) -> &'a [u16] {
    // SAFETY: by the contract above no unit past the NUL is read.
    let length = (0..).take_while(|&at| unsafe { *text.add(at) } != 0);
    // SAFETY: `length` units were just read.
    unsafe { std::slice::from_raw_parts(text, length.count()) }
}

/// A folder as the system knows it, whatever the variables of the environment say.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    let mut written = ptr::null_mut();
    // SAFETY: a folder, no flags, the user of this process, and a place for the path.
    let done = unsafe { SHGetKnownFolderPath(id, 0, ptr::null_mut(), &mut written) };
    // It is to be freed also when the call fails.
    let _owned = TaskMemory(written);
    if done < 0 || written.is_null() {
        return None;
    }
    // SAFETY: a NUL terminated path, alive while `_owned` is.
    Some(OsString::from_wide(unsafe { units(written) }).into())
}

/// The disks of this computer.
pub(super) struct System;

impl Disk for System {
    /// Links and junctions are followed: what is judged is what will be run.
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        fs::canonicalize(path).ok()?.to_str().and_then(local_path)
    }

    fn on_fixed_drive(&self, path: &Path) -> bool {
        // `C:\`, of a path of the form `C:\...`.
        let root: Vec<u16> = path.as_os_str().encode_wide().take(3).chain([0]).collect();
        // SAFETY: a NUL terminated root.
        unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        let folders = [&FOLDERID_ProgramFiles, &FOLDERID_ProgramFilesX64];
        let known = folders.into_iter().filter_map(known_folder);
        known.filter_map(|folder| self.resolve(&folder)).collect()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        let entries = fs::read_dir(folder).ok()?.take(MAX_ENTRIES + 1);
        entries
            .map(|entry| entry.ok().map(|found| found.path()))
            .collect()
    }

    fn read(&self, path: &Path) -> Option<Element> {
        let attributes = fs::symlink_metadata(path).ok()?.file_attributes();
        let security = acl::query(path).ok()?;
        Some(Element {
            attributes,
            security,
        })
    }
}

pub(super) fn read(path: &Path) -> Result<Security, PlatformError> {
    acl::query(path).map_err(system("read the permissions"))
}
