use std::io;
use std::path::{Path, PathBuf};

use ip_model::ModelError;
use thiserror::Error;

/// Why an operation on the files failed.
#[derive(Debug, Error)]
pub enum StoreError {
    /// The system refused an operation.
    #[error("cannot {action} {}: {source}", path.display())]
    Io {
        /// What was being done.
        action: &'static str,
        /// The file or folder.
        path: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// No folder to put the data in.
    #[error("cannot find the data folder: {0} is not set")]
    NoDataFolder(&'static str),
    /// A list of profiles with none, which the C# program cannot open.
    #[error("a profile list must hold at least one profile")]
    NoProfiles,
    /// The data folder is the folder of the C# program, holds it or is inside it.
    #[error("{} overlaps the folder of the original program", .0.display())]
    OverlapsOriginal(PathBuf),
    /// A name or path that would lead out of the folder it belongs to, or that Windows
    /// cannot hold.
    #[error("unsafe file name: {0:?}")]
    UnsafeName(String),
    /// The system gave no random bytes.
    #[error("no random numbers: {0}")]
    Random(getrandom::Error),
    /// The items of a profile cannot be read, or are gone though they were saved once,
    /// so they cannot be exported.
    #[error("the items of the profile are damaged, see {}", .0.display())]
    DamagedItems(PathBuf),
    /// The archive cannot be read or written.
    #[error("archive: {0}")]
    Zip(#[from] zip::result::ZipError),
    /// The archive lacks a document every profile has.
    #[error("the archive lacks {0}")]
    Incomplete(&'static str),
    /// A document of the archive is not one of the program.
    #[error("{entry} of the archive cannot be read: {source}")]
    Unreadable {
        /// Name of the document.
        entry: &'static str,
        /// What is wrong with it.
        source: ModelError,
    },
    /// More entries or more bytes than [`crate::ImportLimits`] allows.
    #[error("the archive is larger than allowed")]
    TooLarge,
}

/// Turns what the system said about `path` into a [`StoreError`].
pub(crate) fn io_error(
    action: &'static str,
    path: &Path,
) -> impl FnOnce(io::Error) -> StoreError + use<> {
    let path = path.to_path_buf();
    move |source| StoreError::Io {
        action,
        path,
        source,
    }
}
