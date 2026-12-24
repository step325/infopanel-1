use std::io;

use thiserror::Error;

/// Why the system could not do what was asked.
#[derive(Debug, Error)]
pub enum PlatformError {
    /// Not available on this system, or not written for it yet.
    #[error("{0} is not supported on this system")]
    Unsupported(&'static str),
    /// The system refused an operation.
    #[error("cannot {action}: {source}")]
    System {
        /// What was being done.
        action: &'static str,
        /// What the system said.
        source: io::Error,
    },
    /// The data folders cannot be told.
    #[error(transparent)]
    Folders(#[from] ip_store::StoreError),
    /// The system thread is not working.
    #[error("the system thread {0}")]
    Thread(&'static str),
    /// Something that is not opened.
    #[error(transparent)]
    Open(#[from] crate::OpenRefusal),
    /// The shell of the user cannot be reached, so nothing was opened: this program does
    /// not open anything itself, as that would run it with the rights of an
    /// administrator. It carries the path or the address, to be shown.
    #[error("nothing was opened, as Explorer cannot be reached: open it yourself: {0}")]
    NotOpened(String),
    /// A scheduled task that is not one of this program.
    #[error("{0:?} is not a task of this program")]
    ForeignTask(String),
    /// Others than administrators can change the program or a folder that leads to it,
    /// so it is not to be started with their rights unasked.
    #[error(
        "{} can be changed without the rights of an administrator: move the folder of \
         the program where only administrators can write, for example under \
         C:\\Program Files",
        .0.display()
    )]
    UnprotectedProgram(std::path::PathBuf),
    /// The path of the executable has no folder.
    #[error("the folder of the program cannot be told from {}", .0.display())]
    NoProgramFolder(std::path::PathBuf),
}

/// Turns what the system said while doing `action` into a [`PlatformError`].
pub(crate) fn system(action: &'static str) -> impl FnOnce(io::Error) -> PlatformError {
    move |source| PlatformError::System { action, source }
}
