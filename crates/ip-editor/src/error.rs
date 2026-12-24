use std::path::PathBuf;

use ip_model::ModelError;
use ip_store::StoreError;
use thiserror::Error;

/// Why an operation of the editor failed.
#[derive(Debug, Error)]
pub enum EditorError {
    /// The files could not be read or written.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The items of the profile cannot be read: opening them as an empty list and
    /// saving would replace them.
    #[error("the items of the profile are damaged, see {}", .0.display())]
    Damaged(PathBuf),
    /// What is being pasted is not a list of items.
    #[error("the clipboard does not hold display items: {0}")]
    Clipboard(#[from] ModelError),
    /// A web image and a table show the sensor of a plugin only.
    #[error("this item can only show the sensor of a plugin")]
    NotFromPlugin,
}
