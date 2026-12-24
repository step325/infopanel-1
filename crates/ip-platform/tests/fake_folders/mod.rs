//! Made up variables and made up folders of Windows, as the system would tell them.

#![allow(dead_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ip_platform::{AppFolders, PlatformError, SystemFolders};
use ip_store::Platform;

pub const USER_SID: &str = "S-1-5-21-1-2-3-1001";

pub const WINDOWS: [(&str, &str); 2] = [("LOCALAPPDATA", "/local"), ("ProgramData", "/all")];

pub fn variables<'a>(set: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    |name| {
        let found = set.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| OsString::from(value))
    }
}

pub fn program() -> &'static Path {
    Path::new("/apps/infopanel-rs/infopanel-rs.exe")
}

pub fn system() -> SystemFolders {
    SystemFolders {
        profile: Some("/local".into()),
        program_files: vec!["/disk/Program Files".into(), "/disk/Programs (x86)".into()],
        windows: Some("/disk/Windows".into()),
        on_network: None,
        user: Some(USER_SID.into()),
    }
}

pub fn found(platform: Platform, set: &[(&str, &str)]) -> Result<AppFolders, PlatformError> {
    AppFolders::find(platform, variables(set), program(), None, &system())
}

/// The same with a data folder asked for.
pub fn found_at(
    platform: Platform,
    set: &[(&str, &str)],
    data: impl Into<PathBuf>,
) -> Result<AppFolders, PlatformError> {
    let data = Some(data.into());
    AppFolders::find(platform, variables(set), program(), data, &system())
}
