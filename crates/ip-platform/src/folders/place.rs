//! Where the data folder of an elevated program may be. It writes and removes there with
//! its rights, so the folder is none of those of the program, of Windows or of the added
//! plugins, and without `--data-dir` it is in the folder of the user. It is on no server
//! and no drive of the network. What cannot be told refuses. All of it is what is there
//! at the start: where the folder led is given back, to hold the program to it later.

use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;
use ip_store::{followable, leads_to, resolved};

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
    /// Whether a resolved path is on a drive of the network, as a letter mapped to a
    /// server; asked to the system, so not there where there is none.
    pub on_network: Option<fn(&Path) -> bool>,
    /// The identifier of the user of the process, `S-1-...`.
    pub user: Option<String>,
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
                on_network: Some(crate::protection::on_network_drive),
                user: crate::privilege::user_sid().ok(),
            }
        }
        #[cfg(not(windows))]
        {
            Self::default()
        }
    }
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

/// Whether the text of a resolved path names a server. Windows starts every resolved
/// path with `\\?\`, a disk too, so the rule about what is written does not serve.
fn on_server(led: &Path) -> bool {
    let text = led.to_string_lossy().to_ascii_lowercase();
    text.starts_with(r"\\?\unc\")
}

/// Judges the data folder of an elevated program and gives where it leads; `asked` when it was given with
/// `--data-dir`, which may then be anywhere else.
pub(super) fn judge(
    folders: &AppFolders,
    system: &SystemFolders,
    asked: bool,
) -> Result<PathBuf, PlatformError> {
    let data = &folders.data;
    if is_remote_or_device(&data.to_string_lossy()) || followable(data).is_err() {
        return Err(PlatformError::UnclearDataFolder(data.clone()));
    }
    // Asked once: what is judged is what the program is later held to.
    let led = leads_to(data);
    judge_led(folders, system, asked, &led)?;
    Ok(led)
}

/// [`judge`] of where the data folder leads.
fn judge_led(
    folders: &AppFolders,
    system: &SystemFolders,
    asked: bool,
    led: &Path,
) -> Result<(), PlatformError> {
    let data = &folders.data;
    if on_server(led) || system.on_network.is_some_and(|on_network| on_network(led)) {
        return Err(PlatformError::UnclearDataFolder(data.clone()));
    }
    let meets = |folder: &Path| meet(data, folder) || meet(led, folder);
    if folders.plugins.parent().is_some_and(meets) {
        return Err(PlatformError::DataAmongPlugins(data.clone()));
    }
    let among = |folder: &&Path| meets(folder);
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
    if !inside(led, profile) {
        return Err(PlatformError::DataOutsideProfile {
            data: data.clone(),
            profile: profile.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{AppFolders, PlatformError, SystemFolders, judge_led, on_server};

    /// The forms Windows resolves to, which start with `\\?\` for a disk too.
    #[test]
    fn a_resolved_path_of_a_server_is_told_from_one_of_a_drive() {
        for server in [r"\\?\UNC\server\share", r"\\?\unc\server\share\data"] {
            assert!(on_server(Path::new(server)), "{server}");
        }
        for drive in [r"\\?\c:\users\x", r"\\?\C:\unc\data", "/home/x/unc"] {
            assert!(!on_server(Path::new(drive)), "{drive}");
        }
    }

    /// Only a test of the whole judgement would not see the rule taken out of it: no path
    /// resolves to a server on Linux.
    #[test]
    fn a_data_folder_that_leads_to_a_server_is_refused() {
        let folders = AppFolders {
            data: "/own/data".into(),
            original: "/local/InfoPanel".into(),
            logs: "/own/data/logs".into(),
            plugins: "/all/infopanel-rs/plugins".into(),
            host_data: "/all/infopanel-rs/hosts".into(),
            program: "/apps/infopanel-rs".into(),
            protected_plugins: true,
            data_leads: None,
        };
        let system = SystemFolders {
            program_files: vec!["/disk/Program Files".into()],
            windows: Some("/disk/Windows".into()),
            ..SystemFolders::default()
        };
        let judged = |led| judge_led(&folders, &system, true, Path::new(led));
        assert!(judged("/own/data").is_ok());
        let refused = judged(r"\\?\unc\server\share\data");
        let unclear = matches!(refused, Err(PlatformError::UnclearDataFolder(_)));
        assert!(unclear, "{refused:?}");
    }
}
