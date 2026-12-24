//! Where the program keeps and finds its files. The data folders are those of
//! `ip-store`; here are added the ones it does not hold.
//!
//! The plugins the user adds are run by their hosts with the rights of the program. On
//! Windows, where it is elevated, they are kept where only administrators write, made
//! and judged by [`crate::ensure_protected_folder`] and
//! [`crate::check_protected_tree`]. Those of the C# program are not taken from there:
//! the user adds them again.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ip_store::{Folders, Platform, resolved};

use crate::PlatformError;
use crate::error::system;

/// The folders of the program. Nothing is created by asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppFolders {
    /// Data of this program. Not to be written before the first run of `ip-store`.
    pub data: PathBuf,
    /// Data of the C# program, only ever read.
    pub original: PathBuf,
    /// The log files.
    pub logs: PathBuf,
    /// Plugins added by the user: on Windows `<ProgramData>\infopanel-rs\plugins`,
    /// outside the data folder.
    pub plugins: PathBuf,
    /// Folder of the executable, with the helpers and the bundled plugins.
    pub program: PathBuf,
    /// Whether `plugins` is the protected folder of an elevated program, which the data
    /// folder neither takes along nor meets.
    pub protected_plugins: bool,
}

/// Whether one of the two paths is the other or holds it, whatever the case of the ASCII
/// letters.
fn within(one: &Path, other: &Path) -> bool {
    let mut both = one.components().zip(other.components());
    both.all(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
}

/// Whether the two folders meet, as they are written or where each leads ([`resolved`]).
/// It is what is there at the start: a link made or changed afterwards is not seen.
fn meet(one: &Path, other: &Path) -> bool {
    within(one, other) || within(&resolved(one), &resolved(other))
}

impl AppFolders {
    /// The folders of the machine and of the executable that is running, with `data` as
    /// the data folder when one is asked for.
    pub fn from_environment(data: Option<PathBuf>) -> Result<Self, PlatformError> {
        let executable = env::current_exe().map_err(system("find the program"))?;
        let platform = if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        };
        Self::find(platform, |name| env::var_os(name), &executable, data)
    }

    /// The folders, given how to read an environment variable and where the executable
    /// is. `data` takes the place of the data folder: what is inside follows it, the
    /// protected folder of the plugins stays where it is.
    ///
    /// Refuses a data folder that is, holds or is inside `<ProgramData>\infopanel-rs`:
    /// the program writes in its data folder what the user gave it. Only the folder that
    /// will be used is judged, so another one is the way out of that of the user.
    pub fn find(
        platform: Platform,
        variable: impl Fn(&str) -> Option<OsString>,
        executable: &Path,
        data: Option<PathBuf>,
    ) -> Result<Self, PlatformError> {
        let Folders {
            data: usual,
            original,
        } = Folders::find(platform, &variable)?;
        let data = data.unwrap_or(usual);
        let plugins = match platform {
            Platform::Windows => variable("ProgramData")
                .map(PathBuf::from)
                .filter(|path| path.has_root())
                .ok_or(PlatformError::NoProgramData)?
                .join("infopanel-rs")
                .join("plugins"),
            Platform::Linux => data.join("plugins"),
        };
        let program = executable
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .ok_or_else(|| PlatformError::NoProgramFolder(executable.to_path_buf()))?;
        Self {
            logs: data.join("logs"),
            plugins,
            data,
            original,
            program: program.to_path_buf(),
            protected_plugins: platform == Platform::Windows,
        }
        .apart()
    }

    /// The check of [`Self::find`] on the two folders.
    fn apart(self) -> Result<Self, PlatformError> {
        let protected = self.plugins.parent().filter(|_| self.protected_plugins);
        if protected.is_some_and(|protected| meet(&self.data, protected)) {
            return Err(PlatformError::DataAmongPlugins(self.data));
        }
        Ok(self)
    }
}
