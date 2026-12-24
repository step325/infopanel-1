//! Where the data folder of an elevated program may be. It writes and removes there with
//! its rights, so the folder is none of those of the program, of Windows or of the added
//! plugins, and without `--data-dir` it is in the folder of the user. What cannot be told
//! refuses. All of it is what is there at the start: a link made later is not seen here.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;
use ip_store::resolved;

use super::{AppFolders, meet, within};
use crate::PlatformError;

/// Folders of Windows as the system tells them, not the environment, which a program
/// without rights of the user can set.
#[derive(Debug, Clone, Default)]
pub struct SystemFolders {
    /// The folder of the user.
    pub profile: Option<PathBuf>,
    /// The program folders, of 64 and of 32 bit programs.
    pub program_files: Vec<PathBuf>,
    /// The folder of Windows.
    pub windows: Option<PathBuf>,
}

impl SystemFolders {
    /// What this computer tells; nothing where the program is not elevated.
    pub(super) fn of_this_machine() -> Self {
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Shell::{
                FOLDERID_Profile, FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX64,
                FOLDERID_ProgramFilesX86, FOLDERID_Windows, KF_FLAG_DONT_VERIFY,
            };
            let told = |id| crate::known::known_folder(id, KF_FLAG_DONT_VERIFY as u32);
            let programs = [
                &FOLDERID_ProgramFiles,
                &FOLDERID_ProgramFilesX64,
                &FOLDERID_ProgramFilesX86,
            ];
            Self {
                profile: told(&FOLDERID_Profile),
                // All of them or none: a missing one would be a folder left unjudged.
                program_files: (programs.into_iter().map(told))
                    .collect::<Option<_>>()
                    .unwrap_or_default(),
                windows: told(&FOLDERID_Windows),
            }
        }
        #[cfg(not(windows))]
        {
            Self::default()
        }
    }
}

/// Whether where each part of `path` leads can be told: a link that leads nowhere could
/// lead anywhere once its end is made. A part that is not there at all leads nowhere else.
fn followable(path: &Path) -> bool {
    let mut parts = path.ancestors().filter(|part| !part.as_os_str().is_empty());
    parts.all(|part| match fs::symlink_metadata(part) {
        Ok(_) => part.canonicalize().is_ok(),
        Err(error) => error.kind() == ErrorKind::NotFound,
    })
}

/// Whether `data` is below `profile`, not the folder itself, for where both lead.
fn inside(data: &Path, profile: &Path) -> bool {
    let (data, profile) = (resolved(data), resolved(profile));
    within(&profile, &data) && data.components().count() > profile.components().count()
}

/// The program folder, the folder of Windows and the program folders, if all are told.
fn kept<'a>(
    folders: &'a AppFolders,
    system: &'a SystemFolders,
) -> Result<Vec<&'a Path>, PlatformError> {
    let unknown = PlatformError::SystemFolderUnknown;
    let windows = system.windows.as_deref().ok_or(unknown("of Windows"))?;
    if system.program_files.is_empty() {
        return Err(unknown("Program Files"));
    }
    let programs = system.program_files.iter().map(PathBuf::as_path);
    let mut kept = vec![folders.program.as_path(), windows];
    kept.extend(programs);
    Ok(kept)
}

/// Judges the data folder of an elevated program; `asked` when it was given with
/// `--data-dir`, which may then be anywhere else.
pub(super) fn judge(
    folders: &AppFolders,
    system: &SystemFolders,
    asked: bool,
) -> Result<(), PlatformError> {
    let data = &folders.data;
    if is_remote_or_device(&data.to_string_lossy()) || !followable(data) {
        return Err(PlatformError::UnclearDataFolder(data.clone()));
    }
    let plugins = folders.plugins.parent();
    if plugins.is_some_and(|plugins| meet(data, plugins)) {
        return Err(PlatformError::DataAmongPlugins(data.clone()));
    }
    let among = |folder: &&Path| meet(data, folder);
    if let Some(folder) = kept(folders, system)?.into_iter().find(among) {
        return Err(PlatformError::DataAmongSystem {
            data: data.clone(),
            folder: folder.to_path_buf(),
        });
    }
    if asked {
        return Ok(());
    }
    let profile = system.profile.as_ref().filter(|profile| profile.has_root());
    let unknown = PlatformError::SystemFolderUnknown("of this user");
    let profile = profile.ok_or(unknown)?;
    if !inside(data, profile) {
        return Err(PlatformError::DataOutsideProfile {
            data: data.clone(),
            profile: profile.clone(),
        });
    }
    Ok(())
}
