//! The names made from the data folder, the files beside it and whom a waiting start
//! has asked.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ip_store::{DataDir, StoreError};

use crate::process::of_this_program_since;

/// The name under which `data` is claimed: the same for every spelling of the path with
/// trailing separators and, on Windows, any case.
pub fn instance_name(data: &Path) -> String {
    let plain: PathBuf = data.components().collect();
    let mut text = plain.to_string_lossy().into_owned();
    if cfg!(windows) {
        text = text.to_lowercase();
    }
    // FNV-1a, 64 bits: stable between versions, unlike the hasher of the library.
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("infopanel-rs-{hash:016x}")
}

/// `data` with `suffix` added to its name.
pub(super) fn beside(data: &Path, suffix: &str) -> PathBuf {
    // Without the trailing separator that would put the files inside.
    let mut name: OsString = data.components().collect::<PathBuf>().into_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Writes the number of this process beside the claim, for a later start to read. To be
/// called once the data folder is open, never by the claim: the program is elevated, and
/// only `data` knows whether the folder still leads where it was judged to. Best effort:
/// a start that comes between the claim and this finds no number, or one that names no
/// run of this program, and without it a program that does not answer is reported with
/// none.
///
/// Anyone of the user can put a link at this name: see [`DataDir::write_beside`].
pub fn record_process(data: &DataDir) -> Result<(), StoreError> {
    data.write_beside("pid", std::process::id().to_string().as_bytes())
}

/// Takes the number away, to be called as the program ends, before its claim is given
/// up: see [`DataDir::remove_beside`]. Where Windows follows the junctions of others
/// ([`crate::junctions_followed`]) it stays: deleting it after a check would leave the
/// same race as a write, and it is believed only of a copy of this program.
pub fn forget_process(data: &DataDir) -> Result<(), StoreError> {
    forget_unless_followed(data, crate::junctions_followed().is_some())
}

fn forget_unless_followed(data: &DataDir, followed: bool) -> Result<(), StoreError> {
    if followed {
        return Ok(());
    }
    data.remove_beside("pid")
}

/// The number beside the claim, while it names a run of this program that was there when
/// it was written: the file of a run that did not end well stays, and its number passes
/// to any other process.
pub(super) fn recorded_process(data: &Path) -> Option<u32> {
    let file = beside(data, ".pid");
    // Anyone of the user can put something else at the name: only a plain file is read.
    let about = fs::symlink_metadata(&file).ok().filter(|m| m.is_file())?;
    let number = fs::read_to_string(&file).ok()?.trim().parse().ok()?;
    of_this_program_since(number, about.modified().ok()?).then_some(number)
}

/// The programs a waiting start has asked: the one that ran, and each that took its
/// place, which has not seen the request. They are told apart by the process number
/// recorded beside the claim.
#[derive(Debug, Default)]
pub(super) struct Asking(Option<Option<u32>>);

/// What a waiting start has to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ask {
    /// Ask, discarding any answer to an earlier start.
    First,
    /// Ask the program that took the place, keeping the answer it may have given.
    Again,
    /// Wait: this program has been asked.
    Wait,
}

impl Asking {
    /// What to do, now that the recorded number of the holder is `holder`.
    pub(super) fn of(&mut self, holder: Option<u32>) -> Ask {
        let next = match self.0 {
            None => Ask::First,
            Some(asked) if holder.is_some() && holder != asked => Ask::Again,
            Some(_) => return Ask::Wait,
        };
        self.0 = Some(holder);
        next
    }
}

#[cfg(test)]
mod tests;
