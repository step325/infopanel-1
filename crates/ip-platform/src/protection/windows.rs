//! What Windows tells the judgement: paths, disks, the program folders, what a folder
//! holds, attributes and permissions. What cannot be read is told as `None`.

use std::ffi::c_void;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;
use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX64};

use super::listing::gathered;
use super::{Disk, Element, Security, local_path};
use crate::PlatformError;
use crate::error::system;
use crate::known::{known_folder, units};

mod acl;
mod create;
#[cfg(test)]
mod system_tests;
#[cfg(test)]
mod tests;

pub(super) use create::create;

/// Memory that the system allocated with `LocalAlloc`.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: allocated by the system with `LocalAlloc`, freed once; null is ignored.
        unsafe { LocalFree(self.0) };
    }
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
        let known = folders.into_iter().filter_map(|id| known_folder(id, 0));
        known.filter_map(|folder| self.resolve(&folder)).collect()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        let entries = fs::read_dir(folder).ok()?;
        gathered(entries.map(|entry| entry.map(|found| found.path())))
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
