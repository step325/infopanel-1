//! The walk of the folder of the program: everything in it can be loaded or run by it.

use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;

use super::{Disk, ON_FOLDER, ON_PROGRAM, holds};
use crate::PlatformError;

/// The most files and folders the folder of the program may hold: the walk runs at
/// every start.
pub const MAX_ENTRIES: usize = 20_000;

const DIRECTORY: u32 = 0x10;
const DEVICE: u32 = 0x40;
const REPARSE_POINT: u32 = 0x400;

/// Whether `path`, listed in its folder, is a folder; `None` if it is not protected. A
/// link, a junction or any other reparse point is not, nor what cannot be read, nor a
/// name that the system would take for another one.
fn judged(path: &Path, disk: &impl Disk) -> Option<bool> {
    let name = path.file_name()?.to_string_lossy();
    if name.ends_with(['.', ' ']) || is_remote_or_device(&path.to_string_lossy()) {
        return None;
    }
    let element = disk.read(path)?;
    if element.attributes & (REPARSE_POINT | DEVICE) != 0 {
        return None;
    }
    let folder = element.attributes & DIRECTORY != 0;
    let forbidden = if folder { ON_FOLDER } else { ON_PROGRAM };
    holds(&element.security, forbidden).then_some(folder)
}

/// Judges every file and folder inside `top`, a folder at a time in the order of the
/// names, and names the first that others than administrators could change.
pub(super) fn check_inside(top: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    let unprotected = |path: &Path| PlatformError::UnprotectedProgram(path.to_path_buf());
    let mut pending: Vec<PathBuf> = Vec::new();
    let mut seen = 0;
    let mut folder = Some(top.to_path_buf());
    loop {
        if let Some(folder) = folder.take() {
            let mut inside = disk.list(&folder).ok_or_else(|| unprotected(&folder))?;
            seen += inside.len();
            if seen > MAX_ENTRIES {
                return Err(PlatformError::CrowdedProgramFolder(top.to_path_buf()));
            }
            // The last is taken first.
            inside.sort_unstable_by(|a, b| b.cmp(a));
            pending.append(&mut inside);
        }
        let Some(path) = pending.pop() else {
            return Ok(());
        };
        if judged(&path, disk).ok_or_else(|| unprotected(&path))? {
            folder = Some(path);
        }
    }
}
