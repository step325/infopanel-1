//! Writing the entries of a plan into a new folder.

use std::fs::{self, File};
use std::io::{self, Read, Seek};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use super::{ArchivePlan, InstallError};

/// Extracts into `folder`, which must be new. At most `bytes` are written, whatever the
/// archive declares.
pub(super) fn extract<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    plan: &ArchivePlan,
    folder: &Path,
    mut bytes: u64,
) -> Result<(), InstallError> {
    fs::create_dir(folder)?;
    for entry in &plan.entries {
        let target: PathBuf = folder.join(entry.parts.iter().collect::<PathBuf>());
        if entry.is_dir {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut written = File::create_new(&target)?;
        let file = archive.by_index(entry.index)?;
        let limit = bytes.saturating_add(1);
        let copied = io::copy(&mut file.take(limit), &mut written)?;
        bytes = bytes.checked_sub(copied).ok_or(InstallError::TooLarge)?;
    }
    Ok(())
}
