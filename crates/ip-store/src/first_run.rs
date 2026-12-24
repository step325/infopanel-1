//! The first start: the folder of the C# program is copied, and only ever read.

use std::fs;
use std::path::{Path, PathBuf};

use crate::atomic::sibling;
use crate::error::io_error;
use crate::{DataDir, StoreError};

/// What the C# program and its Linux port keep that this program must not take over:
/// logs, downloaded installers, the account token and the files of a running instance.
const LEFT_BEHIND: [&str; 5] = ["logs", "updates", "auth.bin", ".lock", ".show-request"];
/// Far deeper than the program goes; stops a loop of symbolic links.
const DEEPEST: usize = 16;

/// What [`first_run`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstRun {
    /// The data folder was already there.
    Existing,
    /// There is no folder of the C# program to copy.
    NoOriginal,
    /// The folder was copied.
    Copied {
        /// How many files.
        files: usize,
    },
}

/// `path` with links and `..` resolved, as far as it exists; on Windows also junctions
/// and short names, and all in lower case. A link whose target is not there is left as it
/// is written. To compare two folders, not to open them.
pub fn resolved(path: &Path) -> PathBuf {
    let real = path.canonicalize().ok().or_else(|| {
        let parent = path.parent()?;
        let name = path.file_name()?;
        Some(resolved(parent).join(name))
    });
    let real = real.unwrap_or_else(|| path.to_path_buf());
    if cfg!(windows) {
        PathBuf::from(real.to_string_lossy().to_lowercase())
    } else {
        real
    }
}

/// Creates the data folder as a copy of `original`, if it does not exist yet. To be
/// called before anything else is written there.
pub fn first_run(data: &DataDir, original: &Path) -> Result<FirstRun, StoreError> {
    let (own, theirs) = (resolved(data.root()), resolved(original));
    if own.starts_with(&theirs) || theirs.starts_with(&own) {
        return Err(StoreError::OverlapsOriginal(data.root().to_path_buf()));
    }
    if data.root().exists() {
        return Ok(FirstRun::Existing);
    }
    if !original.is_dir() {
        return Ok(FirstRun::NoOriginal);
    }
    // Copied aside and renamed at the end: a copy cut short is not a first start.
    let staging = sibling(data.root(), "first-run");
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(io_error("remove", &staging))?;
    }
    let copied = copy_tree(original, &staging, 0).and_then(|files| {
        fs::rename(&staging, data.root()).map_err(io_error("create", data.root()))?;
        Ok(FirstRun::Copied { files })
    });
    if copied.is_err() {
        // The error of the copy matters more than that of the tidying up.
        drop(fs::remove_dir_all(&staging));
    }
    copied
}

/// Whether an entry of the original folder is left where it is.
fn left_behind(name: &str, depth: usize) -> bool {
    let at_root = depth == 0
        && LEFT_BEHIND
            .iter()
            .any(|left| name.eq_ignore_ascii_case(left));
    at_root || name.to_ascii_lowercase().ends_with(".tmp")
}

/// Copies what a folder holds, links followed, and counts the files.
fn copy_tree(from: &Path, to: &Path, depth: usize) -> Result<usize, StoreError> {
    fs::create_dir_all(to).map_err(io_error("create", to))?;
    let mut files = 0;
    for entry in fs::read_dir(from).map_err(io_error("list", from))? {
        let entry = entry.map_err(io_error("list", from))?;
        let source = entry.path();
        if left_behind(&entry.file_name().to_string_lossy(), depth) {
            continue;
        }
        let target = to.join(entry.file_name());
        // A link that leads nowhere has nothing to copy.
        let Ok(found) = fs::metadata(&source) else {
            continue;
        };
        if found.is_file() {
            fs::copy(&source, &target).map_err(io_error("copy", &source))?;
            files += 1;
        } else if found.is_dir() && depth < DEEPEST {
            files += copy_tree(&source, &target, depth + 1)?;
        }
    }
    Ok(files)
}
