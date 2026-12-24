//! What an archive holds, decided before anything is written: every path is checked, and
//! the layout is one of the two the original takes, a folder `InfoPanel.Name` inside or
//! the files at the root of an archive named `InfoPanel.Name`.

mod layout;
mod runtime;

use std::io::{Read, Seek};

use zip::ZipArchive;

use super::{InstallError, path};

pub use runtime::HOST_RUNTIME;

/// How much an archive may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Files and folders.
    pub entries: usize,
    /// Bytes once extracted.
    pub bytes: u64,
}

impl Default for Limits {
    /// The largest plugin of the catalogue seen is under 10 MB.
    fn default() -> Self {
        Self {
            entries: 10_000,
            bytes: 512 * 1024 * 1024,
        }
    }
}

/// One entry to write.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub(super) index: usize,
    /// Its name in the archive, for the errors.
    pub(super) name: String,
    /// Where it goes, under the plugin folder.
    pub(super) parts: Vec<String>,
    pub(super) is_dir: bool,
}

/// An archive that can be installed.
#[derive(Debug, Clone)]
pub struct ArchivePlan {
    /// The folder of the plugin it installs.
    pub folder_name: String,
    /// Entries beside that folder, which are not extracted.
    pub skipped: Vec<String>,
    /// The major version of .NET the plugin needs, set only when the host is older: it
    /// would be installed and then fail to load.
    pub newer_runtime: Option<u32>,
    pub(super) entries: Vec<Entry>,
}

/// Looks into an archive without extracting it. `fallback` names the folder of an archive
/// with the files at its root: the name of the ZIP, or of the repository it comes from.
pub fn inspect_archive<R: Read + Seek>(
    archive: R,
    fallback: Option<&str>,
    limits: Limits,
) -> Result<ArchivePlan, InstallError> {
    plan(&mut ZipArchive::new(archive)?, fallback, limits)
}

pub(super) fn plan<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    fallback: Option<&str>,
    limits: Limits,
) -> Result<ArchivePlan, InstallError> {
    if archive.len() > limits.entries {
        return Err(InstallError::TooLarge);
    }
    let entries = read_entries(archive, limits.bytes)?;
    if entries.is_empty() {
        return Err(InstallError::Empty);
    }
    let (mut plan, dll) = layout::place(entries, fallback)?;
    plan.newer_runtime = runtime::newer_runtime(archive, &dll)?;
    Ok(plan)
}

/// The entries with their checked paths, as the archive lists them.
fn read_entries<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    mut left: u64,
) -> Result<Vec<Entry>, InstallError> {
    let mut entries = Vec::new();
    for index in 0..archive.len() {
        let file = archive.by_index_raw(index)?;
        let name = file.name()?.into_owned();
        left = left
            .checked_sub(file.size())
            .ok_or(InstallError::TooLarge)?;
        let parts = path::parts(&name).filter(|_| !file.is_symlink());
        let Some(parts) = parts else {
            return Err(InstallError::UnsafePath(name));
        };
        let is_dir = file.is_dir() || name.ends_with('\\');
        if !parts.is_empty() {
            entries.push(Entry {
                index,
                name,
                parts,
                is_dir,
            });
        }
    }
    Ok(entries)
}
