//! Whether an open file is also known by another name, a hard link. The rule about links
//! does not see it on a path, and only a file that is appended to in place, as the log,
//! writes into what another name shares.

use std::fs::File;
use std::io;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// How many names the file has.
#[cfg(not(windows))]
fn names(file: &File) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    Ok(file.metadata()?.nlink())
}

#[cfg(windows)]
use windows::names;

/// Whether `file` has more than one name. It asks the open file, so what is asked about
/// is what is written.
pub fn has_other_names(file: &File) -> io::Result<bool> {
    Ok(names(file)? > 1)
}
