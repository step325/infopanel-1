//! The walk of a folder whose content is loaded or run: that of the program and that of
//! the added plugins.

use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;

use super::{Disk, ON_FOLDER, ON_PROGRAM, Security, holds};
/// The most files and folders a walked folder may hold: the walk runs at every start of
/// the program, or of a plugin host.
pub const MAX_ENTRIES: usize = 20_000;

pub(super) const DIRECTORY: u32 = 0x10;
pub(super) const DEVICE: u32 = 0x40;
pub(super) const REPARSE_POINT: u32 = 0x400;

/// Why a folder does not pass.
pub(super) enum Fault {
    /// The first element that others could change, or that cannot be told.
    Unprotected(PathBuf),
    /// More than [`MAX_ENTRIES`] files and folders.
    Crowded,
}

/// What the walk asks of each element.
pub(super) struct Rule {
    /// Whether the permissions of an element, a folder or not, pass.
    pub(super) allows: fn(&Security, bool) -> bool,
    /// Whether an element listed and then not found is passed over, as a log that is
    /// rotated while the folder is walked.
    pub(super) skips_vanished: bool,
}

/// For what is run or loaded: others than administrators change nothing.
pub(super) const RUN: Rule = Rule {
    allows: |security, folder| holds(security, if folder { ON_FOLDER } else { ON_PROGRAM }),
    skips_vanished: false,
};

/// Why an element does not pass.
enum Unjudged {
    /// For its name, its attributes or its permissions.
    Refused,
    /// The reading did not find it or could not read it.
    Unread,
}

/// Whether `path`, listed in its folder, is a folder, if it is protected. A link, a
/// junction or any other reparse point is not, nor what cannot be read, nor a name that
/// the system would take for another one.
fn judged(path: &Path, disk: &impl Disk, rule: &Rule) -> Result<bool, Unjudged> {
    let name = path.file_name().ok_or(Unjudged::Refused)?.to_string_lossy();
    if name.ends_with(['.', ' ']) || is_remote_or_device(&path.to_string_lossy()) {
        return Err(Unjudged::Refused);
    }
    let element = disk.read(path).ok_or(Unjudged::Unread)?;
    if element.attributes & (REPARSE_POINT | DEVICE) != 0 {
        return Err(Unjudged::Refused);
    }
    let folder = element.attributes & DIRECTORY != 0;
    let passes = (rule.allows)(&element.security, folder);
    passes.then_some(folder).ok_or(Unjudged::Refused)
}

/// Judges every file and folder inside `top`, a folder at a time in the order of the
/// names, and names the first that others than administrators could change.
pub(super) fn check_inside(top: &Path, disk: &impl Disk, rule: &Rule) -> Result<(), Fault> {
    let gone = |path: &Path| rule.skips_vanished && path != top && disk.vanished(path);
    let unprotected = |path: &Path| Fault::Unprotected(path.to_path_buf());
    let mut pending: Vec<PathBuf> = Vec::new();
    let mut seen = 0;
    let mut folder = Some(top.to_path_buf());
    loop {
        if let Some(folder) = folder.take() {
            let listed = disk.list(&folder).or_else(|| gone(&folder).then(Vec::new));
            let mut inside = listed.ok_or_else(|| unprotected(&folder))?;
            seen += inside.len();
            if seen > MAX_ENTRIES {
                return Err(Fault::Crowded);
            }
            // The last is taken first.
            inside.sort_unstable_by(|a, b| b.cmp(a));
            pending.append(&mut inside);
        }
        let Some(path) = pending.pop() else {
            return Ok(());
        };
        match judged(&path, disk, rule) {
            Ok(true) => folder = Some(path),
            Ok(false) => {}
            Err(Unjudged::Unread) if gone(&path) => {}
            Err(_) => return Err(unprotected(&path)),
        }
    }
}
