//! The PawnIO driver, which gives LibreHardwareMonitor its low level access.
//!
//! It is never distributed: it is detected as `PawnIoHelper.cs` does, and when it is
//! missing the user is sent to [`DOWNLOAD_PAGE`].

mod version;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use std::fmt;

pub use version::Version;
#[cfg(windows)]
pub use windows::detect;

/// Official site of the driver.
pub const DOWNLOAD_PAGE: &str = "https://pawnio.eu/";

/// The oldest version that does not need an update.
pub const MINIMUM: Version = Version::new([2, 0, 0, 0], 4);

/// The driver on this PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// No uninstall entry, or one whose version cannot be read.
    NotInstalled,
    /// Installed, but older than [`MINIMUM`].
    Outdated(Version),
    /// Installed and recent enough.
    Installed(Version),
}

impl Status {
    /// The status given the `DisplayVersion` of the uninstall entry.
    pub fn from_display_version(value: Option<&str>) -> Self {
        match value.and_then(Version::parse) {
            None => Self::NotInstalled,
            Some(version) if version.is_older_than(&MINIMUM) => Self::Outdated(version),
            Some(version) => Self::Installed(version),
        }
    }

    /// True when some version is installed.
    pub fn is_installed(&self) -> bool {
        *self != Self::NotInstalled
    }

    /// True when the installed version is too old.
    pub fn needs_update(&self) -> bool {
        matches!(self, Self::Outdated(_))
    }
}

/// The text of the settings page of the C#.
impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInstalled => f.write_str("Not installed"),
            Self::Outdated(version) => {
                write!(f, "Outdated (v{version}, requires v{MINIMUM} or higher)")
            }
            Self::Installed(version) => write!(f, "Installed (v{version})"),
        }
    }
}
