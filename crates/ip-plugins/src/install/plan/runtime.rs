//! The .NET version a plugin is built for, read from the text its DLL carries for
//! `TargetFrameworkAttribute`. A later one than that of the host does not load.

use std::io::{self, Read, Seek};

use zip::ZipArchive;

use super::Entry;
use crate::install::InstallError;

/// The major version of .NET of the shipped host (`dotnet/InfoPanel.Plugins.Host.Rs`).
pub const HOST_RUNTIME: u32 = 8;

const MARKER: &[u8] = b".NETCoreApp,Version=v";

/// Only this much of a DLL is looked at.
const MAX_DLL: u64 = 64 * 1024 * 1024;

/// The version the DLL of `entry` needs, when the host is older.
pub(super) fn newer_runtime<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    entry: &Entry,
) -> Result<Option<u32>, InstallError> {
    let mut dll = Vec::new();
    let file = archive.by_index(entry.index)?;
    io::copy(&mut file.take(MAX_DLL), &mut dll)?;
    Ok(version_of(&dll).filter(|&version| version > HOST_RUNTIME))
}

fn version_of(dll: &[u8]) -> Option<u32> {
    let mut windows = dll.windows(MARKER.len());
    let at = windows.position(|window| window == MARKER)?;
    let rest = dll.get(at + MARKER.len()..)?;
    let digits = rest.iter().take_while(|byte| byte.is_ascii_digit());
    let major: Vec<u8> = digits.copied().collect();
    String::from_utf8(major).ok()?.parse().ok()
}
