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
    /// In the strict mode, what would lead a write, a removal or a copy elsewhere: a
    /// link or junction, something that is not a real folder where one is needed, or a
    /// path that is not plainly in the data folder.
    #[error(
        "{} is a link, a junction or not a real folder, and nothing is done through it: \
         remove the link or use another data folder",
        .0.display()
    )]
    LinkInTheWay(PathBuf),
    /// In the strict mode, a link in the place of what the first copy must not do without:
    /// the folder of the C# program, its settings, its profiles or its pictures. Nothing is created, so
    /// the copy is still to come.
    #[error(
        "{} is a link, a junction or cannot be read, and this program, which runs as \
         administrator, copies no settings, profiles or pictures through one: put a real file or \
         folder there with what it leads to and start again, or, to start without the \
         old data, create the empty folder {} first",
        .link.display(),
        .data.display()
    )]
    LinkInTheOriginal {
        /// What stands in the way, in the folder of the C# program.
        link: PathBuf,
        /// The data folder of this program.
        data: PathBuf,
    },
    /// A file whose extension is none of [`crate::MEDIA_EXTENSIONS`].
    #[error(
        "{0:?} is not an image or a video: choose a file ending in {accepted}",
        accepted = crate::MEDIA_EXTENSIONS.join(", ")
    )]
    NotAnImage(String),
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
