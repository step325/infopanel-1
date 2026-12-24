//! The names made from the data folder, the files beside it and whom a waiting start
//! has asked.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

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

/// Writes the number of this process beside the claim, for a later start to read. Best
/// effort: without it a program that does not answer is reported with no number.
pub(super) fn record_process(data: &Path) {
    let file = beside(data, ".pid");
    if let Some(parent) = file.parent() {
        drop(fs::create_dir_all(parent));
    }
    // Removed first, so that a failed write does not leave the number of an older run.
    drop(fs::remove_file(&file));
    drop(fs::write(file, std::process::id().to_string()));
}

pub(super) fn recorded_process(data: &Path) -> Option<u32> {
    let text = fs::read_to_string(beside(data, ".pid")).ok()?;
    text.trim().parse().ok()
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
