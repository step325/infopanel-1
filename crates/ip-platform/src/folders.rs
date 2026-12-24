//! Where the program keeps and finds its files. The data folders are those of
//! `ip-store`; here are added the ones it does not hold.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ip_store::{Folders, Platform};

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
    /// Plugins added by the user.
    pub plugins: PathBuf,
    /// Plugins added to the C# program, only ever read: on Windows they are outside its
    /// data folder, so the first run does not copy them.
    pub original_plugins: Option<PathBuf>,
    /// Folder of the executable, with the helpers and the bundled plugins.
    pub program: PathBuf,
}

impl AppFolders {
    /// The folders of the machine and of the executable that is running.
    pub fn from_environment() -> Result<Self, PlatformError> {
        let executable = env::current_exe().map_err(system("find the program"))?;
        let platform = if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        };
        Self::find(platform, |name| env::var_os(name), &executable)
    }

    /// The folders, given how to read an environment variable and where the executable
    /// is.
    pub fn find(
        platform: Platform,
        variable: impl Fn(&str) -> Option<OsString>,
        executable: &Path,
    ) -> Result<Self, PlatformError> {
        let Folders { data, original } = Folders::find(platform, &variable)?;
        let original_plugins = match platform {
            Platform::Windows => variable("ProgramData")
                .map(PathBuf::from)
                .filter(|path| path.has_root())
                .map(|all| all.join("InfoPanel").join("plugins")),
            Platform::Linux => None,
        };
        let program = executable
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .ok_or_else(|| PlatformError::NoProgramFolder(executable.to_path_buf()))?;
        Ok(Self {
            logs: data.join("logs"),
            plugins: data.join("plugins"),
            data,
            original,
            original_plugins,
            program: program.to_path_buf(),
        })
    }
}
