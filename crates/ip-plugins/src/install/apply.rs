//! Installing an archive, from the catalogue, chosen by hand or left in the folder.

use std::fs::{self, File};
use std::io::{BufReader, Read, Seek};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use super::plan::plan;
use super::swap::{existing_folder, keep_user_files, swap};
use super::{ArchivePlan, InstallError, Limits, STAGING, extract::extract, unused_folder};

/// A plugin that has just been installed. It keeps its line of `plugins.bin`: one that was
/// off stays off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// Name of its folder; an update keeps the one on disk.
    pub folder_name: String,
    /// The folder.
    pub folder: PathBuf,
    /// Whether there was a version before.
    pub replaced: bool,
    /// Entries of the archive beside the plugin folder, which were not extracted.
    pub skipped: Vec<String>,
    /// The major version of .NET the plugin needs, when the host is older.
    pub newer_runtime: Option<u32>,
}

/// Installs or updates from an archive into `external`, the folder of the added plugins.
/// `fallback` is the folder name of an archive with the files at its root.
pub fn install_archive<R: Read + Seek>(
    external: &Path,
    archive: R,
    fallback: Option<&str>,
) -> Result<Installed, InstallError> {
    let limits = Limits::default();
    let mut archive = ZipArchive::new(archive)?;
    let plan = plan(&mut archive, fallback, limits)?;
    fs::create_dir_all(external)?;
    let existing = existing_folder(external, &plan.folder_name)?;
    let replaced = existing.is_some();
    let folder_name = existing.unwrap_or_else(|| plan.folder_name.clone());
    let staging = unused_folder(external, STAGING, &folder_name);
    let done = build(
        &mut archive,
        &plan,
        external,
        &folder_name,
        &staging,
        replaced,
    );
    if done.is_err() {
        // A leftover is deleted by `recover_installs` if it cannot be now.
        let _ = fs::remove_dir_all(&staging);
    }
    done?;
    Ok(Installed {
        folder: external.join(&folder_name),
        folder_name,
        replaced,
        skipped: plan.skipped,
        newer_runtime: plan.newer_runtime,
    })
}

fn build<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    plan: &ArchivePlan,
    external: &Path,
    name: &str,
    staging: &Path,
    replaced: bool,
) -> Result<(), InstallError> {
    extract(archive, plan, staging, Limits::default().bytes)?;
    if replaced {
        keep_user_files(&external.join(name), staging)?;
    }
    swap(external, name, staging)?;
    Ok(())
}

/// Installs a ZIP the user chose; the file stays where it is.
pub fn install_zip(external: &Path, zip: &Path) -> Result<Installed, InstallError> {
    let stem = zip.file_stem().and_then(|stem| stem.to_str());
    let file = File::open(zip)?;
    install_archive(external, BufReader::new(file), stem)
}

/// Installs the `InfoPanel.*.zip` left in the folder of the plugins, as the original does at
/// startup (`PluginMonitor.cs:82-99`), and deletes those that were installed. Each is on
/// its own: a broken one does not stop the others.
pub fn install_pending_zips(external: &Path) -> Vec<(PathBuf, Result<Installed, InstallError>)> {
    let entries = fs::read_dir(external).into_iter().flatten().flatten();
    let mut zips: Vec<PathBuf> = entries
        .map(|entry| entry.path())
        .filter(|path| is_pending(path))
        .collect();
    zips.sort();
    zips.into_iter()
        .map(|zip| {
            let result = install_zip(external, &zip);
            if result.is_ok() {
                // Left behind, it is only installed again at the next start.
                let _ = fs::remove_file(&zip);
            }
            (zip, result)
        })
        .collect()
}

fn is_pending(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    let name = name.unwrap_or_default().to_ascii_lowercase();
    name.starts_with("infopanel.") && name.ends_with(".zip") && path.is_file()
}
