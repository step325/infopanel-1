//! The data folder of this program and that of the program it replaces.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use crate::StoreError;

/// Name of the folder of this program.
const OWN: &str = "infopanel-rs";
/// Name of the folder of the C# program and of its Linux port.
const ORIGINAL: &str = "InfoPanel";
/// Moves the folder of this program.
const OWN_VARIABLE: &str = "INFOPANEL_RS_DATA_DIR";
/// Moves the folder of the Linux port.
const PORT_VARIABLE: &str = "INFOPANEL_DATA_DIR";

/// Which rules give the folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Under `%LOCALAPPDATA%`.
    Windows,
    /// Under `$XDG_DATA_HOME` or `~/.local/share`.
    Linux,
}

/// The two data folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The folder of this program.
    pub data: PathBuf,
    /// The folder of the C# program, only ever read.
    pub original: PathBuf,
}

impl Folders {
    /// The folders of the machine the program runs on.
    pub fn from_environment() -> Result<Self, StoreError> {
        let platform = if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        };
        Self::find(platform, |name| env::var_os(name))
    }

    /// The folders, given how to read an environment variable.
    pub fn find(
        platform: Platform,
        variable: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self, StoreError> {
        // A relative path would depend on where the program was started from.
        let path = |name| {
            let value = variable(name).map(PathBuf::from);
            value.filter(|path| path.has_root())
        };
        let base = match platform {
            Platform::Windows => path("LOCALAPPDATA")
                .or_else(|| path("USERPROFILE").map(|home| home.join("AppData").join("Local")))
                .ok_or(StoreError::NoDataFolder("LOCALAPPDATA"))?,
            Platform::Linux => path("XDG_DATA_HOME")
                .or_else(|| path("HOME").map(|home| home.join(".local").join("share")))
                .ok_or(StoreError::NoDataFolder("HOME"))?,
        };
        // Only the Linux port can be moved.
        let moved_original = match platform {
            Platform::Windows => None,
            Platform::Linux => path(PORT_VARIABLE),
        };
        Ok(Self {
            data: path(OWN_VARIABLE).unwrap_or_else(|| base.join(OWN)),
            original: moved_original.unwrap_or_else(|| base.join(ORIGINAL)),
        })
    }
}
