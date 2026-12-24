//! The first start: the folder of the C# program is copied, and only ever read.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::io_error;
use crate::first_copy::{copy_original, is_there};
use crate::{DataDir, StoreError};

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
    /// The folder was copied, but for what was not to be taken: under `assets`, files
    /// that are neither images nor videos; in the strict mode, also links, other than
    /// those that refuse the copy.
    CopiedInPart {
        /// How many files.
        files: usize,
        /// How many entries were left out, a folder counting as one.
        skipped: usize,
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
/// called before anything else is written there. The settings arrive with the start with
/// Windows off, as the task of the original is not ours. Under `assets` only images and
/// videos are copied; in the strict mode no link of `original` is followed, and one in the place
/// of the folder, of its settings or of its profiles refuses the whole copy
/// ([`StoreError::LinkInTheOriginal`]).
pub fn first_run(data: &DataDir, original: &Path) -> Result<FirstRun, StoreError> {
    let (own, theirs) = (resolved(data.root()), resolved(original));
    if own.starts_with(&theirs) || theirs.starts_with(&own) {
        return Err(StoreError::OverlapsOriginal(data.root().to_path_buf()));
    }
    data.check_no_link(data.root())?;
    if data.root().exists() {
        return Ok(FirstRun::Existing);
    }
    if !is_there(data, original)? {
        return Ok(FirstRun::NoOriginal);
    }
    // Copied aside and renamed at the end: a copy cut short is not a first start.
    let staging = data.beside("first-run");
    if staging.root().exists() {
        staging.remove_tree(staging.root())?;
    }
    let copied = copy_original(&staging, data.root(), original).and_then(|done| {
        data.check_no_link(data.root())?;
        fs::rename(staging.root(), data.root()).map_err(io_error("create", data.root()))?;
        Ok(done)
    });
    if copied.is_err() {
        // The error of the copy matters more than that of the tidying up.
        drop(staging.remove_tree(staging.root()));
    }
    copied
}
