//! Why the catalogue could not answer or install.

use super::FetchError;
use crate::InstallError;

/// A failure of the catalogue.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// No answer at all.
    #[error(transparent)]
    Fetch(#[from] FetchError),
    /// GitHub answers no more questions from this address for now.
    #[error("GitHub request limit reached")]
    RateLimited {
        /// When it answers again, in seconds since 1970.
        reset: Option<u64>,
    },
    /// The repository or the file is not there.
    #[error("not found on GitHub")]
    NotFound,
    /// Another refusal.
    #[error("GitHub answered with status {0}")]
    Status(u16),
    /// The answer is not what it should be.
    #[error("answer that cannot be read: {0}")]
    Decode(#[from] serde_json::Error),
    /// The release has no plugin archive.
    #[error("the release has no plugin archive")]
    NoDownload,
    /// The address of the archive is not on GitHub.
    #[error("the download is not an address of GitHub")]
    UntrustedUrl,
    /// The download is not as long as the release says.
    #[error("the download is incomplete")]
    Incomplete,
    /// The archive would replace a plugin that nothing says came from this repository. The
    /// user can be asked, and [`Catalog::install_over`](super::Catalog::install_over) called
    /// with `folder` if they agree.
    #[error("the archive would replace another plugin, {folder}")]
    OtherPlugin {
        /// The folder that would be written over.
        folder: String,
        /// What its `.hub` says it is, to be shown to the user.
        hub: Option<String>,
    },
    /// The archive was refused or could not be written.
    #[error(transparent)]
    Install(#[from] InstallError),
}
