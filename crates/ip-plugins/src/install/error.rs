//! Why a plugin was not installed or removed; each is to be told to the user.

use std::io;

/// A refused or failed install or removal.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// Reading or writing files failed; a locked DLL ends here.
    #[error("file error: {0}")]
    Io(#[from] io::Error),
    /// The archive cannot be read.
    #[error("broken archive: {0}")]
    Zip(#[from] zip::result::ZipError),
    /// The archive holds nothing.
    #[error("the archive is empty")]
    Empty,
    /// Neither a folder of the archive nor its name is `InfoPanel.Name`.
    #[error("not a plugin archive: {0} is not named InfoPanel.Name")]
    NotAPlugin(String),
    /// An entry would be written outside its folder, or is not a file name of Windows.
    #[error("unsafe path in the archive: {0:?}")]
    UnsafePath(String),
    /// An entry is inside the folder of another plugin.
    #[error("entry of another plugin folder: {0:?}")]
    OutsideFolder(String),
    /// The DLL named after the folder is not there.
    #[error("the archive has no {0}.dll")]
    MissingDll(String),
    /// Too many entries or too many bytes.
    #[error("the archive is too large")]
    TooLarge,
    /// It would install a folder other than the one judged fit to be written in.
    #[error("the archive installs {0}, not the folder that was checked")]
    OtherFolder(String),
    /// A bundled plugin cannot be removed.
    #[error("a bundled plugin cannot be removed")]
    Bundled,
    /// The folder to remove is not a folder of the added plugins.
    #[error("the folder is not inside the plugin folder")]
    NotInPluginFolder,
}
