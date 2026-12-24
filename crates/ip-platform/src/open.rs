//! Opening a folder, a file or an address with the program the system associates. The
//! program has the rights of an administrator and the paths may come from a plugin, so
//! only folders and text files of this computer, and `https` addresses, pass, and on
//! Windows they are opened by Explorer with the rights of the user.
//!
//! A limit that stays: with the user account control (UAC) turned off Explorer has the
//! rights of an administrator, and so has what it opens.

use std::fs;
use std::net::Ipv6Addr;
use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;
use thiserror::Error;

use crate::PlatformError;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// Where the releases of this program are published.
pub const RELEASES_PAGE: &str = "https://github.com/step325/infopanel-1/releases";

/// The addresses the program itself proposes: the site of the PawnIO driver, the
/// releases, the download of HWiNFO, the guide of the original, the site of HWiNFO,
/// BeadaTools and the repositories of the original and of this fork. Others, such as
/// those of plugins and licenses, are opened too if [`judge_target`] accepts them.
pub const ADDRESSES: [&str; 8] = [
    "https://pawnio.eu/",
    RELEASES_PAGE,
    "https://www.hwinfo.com/download/",
    "https://github.com/emaspa/infopanel-guide",
    "https://www.hwinfo.com/",
    "https://www.nxelec.com/service/beadatools/",
    "https://github.com/habibrehmansg/infopanel",
    "https://github.com/step325/infopanel-1",
];

/// The longest address that is opened.
const MAX_ADDRESS: usize = 2048;

/// The files that may be opened: those of configuration and of text, which the system
/// gives to an editor and never runs.
const TEXT_FILES: [&str; 13] = [
    "cfg", "conf", "config", "csv", "ini", "json", "log", "md", "toml", "txt", "xml", "yaml", "yml",
];

/// Why something is not opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OpenRefusal {
    /// An address that is not a well formed `https` one.
    #[error("only plain https addresses are opened")]
    Address,
    /// Not the full path of something on this computer: relative, of a server or of a
    /// device.
    #[error("only full paths of this computer are opened")]
    NotLocal,
    /// A name the system would read as another one.
    #[error("the name of the file is not a plain one")]
    Name,
    /// Nothing is there.
    #[error("there is no such file or folder")]
    Missing,
    /// A file that is not of configuration or of text: it could be a program.
    #[error("only folders, configuration and text files are opened")]
    Type,
}

/// What may be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenTarget {
    /// An `https` address.
    Address(String),
    /// A folder, ending with a separator.
    Folder(PathBuf),
    /// A text file.
    File(PathBuf),
}

/// An address begins with a scheme of two characters at least; one is a drive.
fn is_address(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        let rest = |c: char| c.is_ascii_alphanumeric() || "+.-".contains(c);
        scheme.len() > 1
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme.chars().all(rest)
    })
}

/// Whether `text` is nothing, or `:` and a port of one to five digits.
fn is_port(text: &str) -> bool {
    let number = |port: &str| {
        let digits = port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit());
        digits && port.parse::<u16>().is_ok()
    };
    text.is_empty() || text.strip_prefix(':').is_some_and(number)
}

/// Whether `authority` is a host of ASCII letters, digits, dots and dashes, or an IPv6
/// address in brackets, then an optional port: no user and no password.
fn is_authority(authority: &str) -> bool {
    if let Some(bracketed) = authority.strip_prefix('[') {
        let address =
            |(host, port): (&str, &str)| host.parse::<Ipv6Addr>().is_ok() && is_port(port);
        return bracketed.split_once(']').is_some_and(address);
    }
    let end = authority.find(':').unwrap_or(authority.len());
    let (host, port) = authority.split_at(end);
    let in_host = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    !host.is_empty() && host.chars().all(in_host) && is_port(port)
}

/// Whether `target` is a well formed `https` address: the scheme in any case, `://`, an
/// authority ([`is_authority`]) and the rest, all of visible ASCII without quotes and no
/// longer than [`MAX_ADDRESS`].
fn is_https(target: &str) -> bool {
    let visible = |c: char| c.is_ascii_graphic() && !matches!(c, '"' | '\'' | '`');
    let Some((scheme, rest)) = target.split_once("://") else {
        return false;
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let formed = scheme.eq_ignore_ascii_case("https") && is_authority(&rest[..end]);
    formed && target.len() <= MAX_ADDRESS && target.chars().all(visible)
}

/// Windows drops the dots and spaces at the end of a name, and reads a colon in it as a
/// stream of the file named before.
fn is_odd(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        let name = name.to_string_lossy();
        name.ends_with(['.', ' ']) || name.contains(':')
    })
}

fn is_text_file(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let known = |listed: &&str| listed.eq_ignore_ascii_case(extension);
    TEXT_FILES.iter().any(known)
}

/// What `target`, a full path or an address, is opened as, or why it is not.
pub fn judge_target(target: &str) -> Result<OpenTarget, OpenRefusal> {
    if target.contains('\0') {
        return Err(OpenRefusal::Name);
    }
    if is_address(target) {
        let address = is_https(target).then(|| OpenTarget::Address(target.to_owned()));
        return address.ok_or(OpenRefusal::Address);
    }
    // Before the disk is touched: looking at a path of a server logs in to it.
    let path = Path::new(target);
    if is_remote_or_device(target) || !path.is_absolute() {
        return Err(OpenRefusal::NotLocal);
    }
    if is_odd(path) {
        return Err(OpenRefusal::Name);
    }
    let found = fs::metadata(path).map_err(|_| OpenRefusal::Missing)?;
    if found.is_dir() {
        // With a separator the system cannot take it for a program of the same name.
        return Ok(OpenTarget::Folder(path.join("")));
    }
    match is_text_file(path) {
        true => Ok(OpenTarget::File(path.to_path_buf())),
        false => Err(OpenRefusal::Type),
    }
}

/// Opens what [`judge_target`] accepts: a folder in the file manager, a file in the
/// program associated with it, an address in the browser. It may wait for the system,
/// so it is not to be called from a thread that draws. When Explorer cannot be asked,
/// [`PlatformError::NotOpened`] carries what was to be opened, to be shown.
pub fn open_in_system(target: &str) -> Result<(), PlatformError> {
    let target = judge_target(target)?;
    #[cfg(windows)]
    {
        windows::open(&target)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Err(PlatformError::Unsupported(
            "opening with the associated program",
        ))
    }
}
