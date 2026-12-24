//! What Windows tells the judgement: paths, disks, the program folders, what a folder
//! holds, attributes and permissions. What cannot be read is told as `None`.

use std::ffi::c_void;
use std::fs;
use std::io::ErrorKind;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOTE};
use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX64};

use super::listing::gathered;
use super::{Disk, Element, Security, local_path};
use crate::PlatformError;
use crate::error::system;
use crate::known::{known_folder, units};

mod acl;
mod create;
mod lock;
mod root;
#[cfg(test)]
mod system_tests;
#[cfg(test)]
mod tests;

pub(super) use create::{create, restrict};
pub(super) use root::Marked;

/// Memory that the system allocated with `LocalAlloc`.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: allocated by the system with `LocalAlloc`, freed once; null is ignored.
        unsafe { LocalFree(self.0) };
    }
}

/// The kind of the drive of `path`, of the form `C:\...`.
fn drive_type(path: &Path) -> u32 {
    // `C:\`, the root of the drive.
    let root: Vec<u16> = path.as_os_str().encode_wide().take(3).chain([0]).collect();
    // SAFETY: a NUL terminated root.
    unsafe { GetDriveTypeW(root.as_ptr()) }
}

/// Whether a resolved path, with or without `\\?\`, is on a drive of the network. Disks
/// that are taken away, as a USB stick, are not.
pub(crate) fn on_network_drive(resolved: &Path) -> bool {
    // Only the letter is looked at: what is not UTF-8 further on does not matter.
    let text = resolved.to_string_lossy();
    let plain = text.strip_prefix(r"\\?\").unwrap_or(&text);
    drive_type(Path::new(plain)) == DRIVE_REMOTE
}

/// The disks of this computer.
pub(super) struct System;

impl Disk for System {
    /// Links and junctions are followed: what is judged is what will be run.
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        fs::canonicalize(path).ok()?.to_str().and_then(local_path)
    }

    fn on_fixed_drive(&self, path: &Path) -> bool {
        drive_type(path) == DRIVE_FIXED
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        let folders = [&FOLDERID_ProgramFiles, &FOLDERID_ProgramFilesX64];
        let known = folders.into_iter().filter_map(|id| known_folder(id, 0));
        known.filter_map(|folder| self.resolve(&folder)).collect()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        let entries = fs::read_dir(folder).ok()?;
        gathered(entries.map(|entry| entry.map(|found| found.path())))
    }

    fn vanished(&self, path: &Path) -> bool {
        let found = fs::symlink_metadata(path);
        found.is_err_and(|error| error.kind() == ErrorKind::NotFound)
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

/// An identifier of the system as text, `S-1-...`.
///
/// # Safety
/// `sid` points to a valid identifier.
pub(crate) unsafe fn sid_text(sid: *mut c_void) -> std::io::Result<String> {
    // SAFETY: by the contract above.
    unsafe { acl::owner_text(sid) }
}

pub(super) fn read(path: &Path) -> Result<Security, PlatformError> {
    acl::query(path).map_err(system("read the permissions"))
}
