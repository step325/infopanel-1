use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// What to do with a program that is not protected.
const COPY_ADVICE: &str = "copy the folder of the program under C:\\Program Files, or \
    unzip it there. Copy it, do not move it: a moved folder keeps its old owner and \
    permissions";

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
    /// Windows does not tell where `ProgramData` is, where the added plugins are.
    #[error("the folder shared by all users (ProgramData) is not known")]
    NoProgramData,
    /// The folder shared by all users was not made by this program, and cannot be set
    /// aside or made anew.
    #[error(
        "{} was not made by this program and cannot be replaced ({source}): the plugins \
         are not started. Delete or rename it as an administrator, then start the program \
         again", .path.display()
    )]
    ForeignShared {
        /// The shared folder.
        path: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// Windows does not tell who the user is, whose folder the plugin hosts write in.
    #[error(
        "Windows does not tell who this user is, so the folder of the plugin hosts cannot \
         be told"
    )]
    NoUserIdentifier,
    /// Others than administrators and the system can read or change what the plugin
    /// hosts write.
    #[error(
        "{} can be read or changed by others than administrators: delete it as an \
         administrator and start the program again",
        .0.display()
    )]
    NotPrivate(PathBuf),
    /// The data folder is, holds or is inside the folder of the protected plugins.
    #[error(
        "the data folder {} is, holds or is inside <ProgramData>\\infopanel-rs, which is \
         kept for the added plugins: choose another one with --data-dir, or restore the \
         folder 'Local AppData' of this user", .0.display()
    )]
    DataAmongPlugins(PathBuf),
    /// The data folder goes through a link whose end cannot be told, or is on a server
    /// or a device: where it would lead cannot be judged.
    #[error(
        "the data folder {} goes through a link that leads nowhere or cannot be read, or \
         is on a server or a device: choose a plain folder of your own with --data-dir",
        .0.display()
    )]
    UnclearDataFolder(PathBuf),
    /// The data folder is, holds or is inside the folder of the program or a folder of
    /// Windows.
    #[error(
        "the data folder {} is, holds or is inside {}, which belongs to the program or to \
         Windows and where nothing of the user is written: choose a folder of your own \
         with --data-dir", data.display(), folder.display()
    )]
    DataAmongSystem {
        /// The data folder.
        data: PathBuf,
        /// The folder of the program or of Windows.
        folder: PathBuf,
    },
    /// Without `--data-dir`, the data folder leads out of the folder of the user.
    #[error(
        "the data folder {} does not lead inside the folder of this user, {}: restore the \
         folder 'Local AppData' of this user, or give a folder of your own with --data-dir",
        data.display(), profile.display()
    )]
    DataOutsideProfile {
        /// The data folder.
        data: PathBuf,
        /// The folder of the user, as Windows tells it.
        profile: PathBuf,
    },
    /// Windows does not tell a folder that the place of the data folder is judged by.
    #[error(
        "Windows does not tell which the folder {0} is, so the data folder cannot be \
             judged"
    )]
    SystemFolderUnknown(&'static str),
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
    /// Others than administrators can change the program, something in its folder or a
    /// folder that leads to it, or it cannot be told: it is not to be started with their
    /// rights unasked. It carries the first such element.
    #[error(
        "{} can be changed without the rights of an administrator, or cannot be \
         checked: {}", .0.display(), COPY_ADVICE
    )]
    UnprotectedProgram(PathBuf),
    /// The program is not in a folder of its own under the program folders of Windows.
    #[error(
        "{} is not in a folder of its own under Program Files: {}",
        .0.display(), COPY_ADVICE
    )]
    OutsideProgramFiles(PathBuf),
    /// The folder of the program holds more than [`crate::MAX_ENTRIES`] elements.
    #[error(
        "{} holds more than {} files and folders, too many to check at every start: take \
         out of it the files that are not of the program, or unzip the program again into \
         a new, empty folder under C:\\Program Files", .0.display(), crate::MAX_ENTRIES
    )]
    CrowdedProgramFolder(PathBuf),
    /// Others than administrators can change the folder of the added plugins, something
    /// in it or a folder that leads to it, or it cannot be told: no plugin of it is to
    /// be started by this program, which is elevated. It carries the first such element.
    #[error(
        "{} can be changed without the rights of an administrator, is a link, or cannot \
         be checked: the added plugins are not started. If it is \
         C:\\ProgramData\\infopanel-rs or inside it, remove it as an administrator, \
         restart the program and add the plugins again; otherwise restore the \
         permissions of Windows on it", .0.display()
    )]
    UnprotectedPlugins(PathBuf),
    /// The folder of the added plugins holds more than [`crate::MAX_ENTRIES`] elements.
    #[error(
        "{} holds more than {} files and folders, too many to check before a plugin \
         starts: remove the plugins that are not used, as an administrator",
        .0.display(), crate::MAX_ENTRIES
    )]
    CrowdedPluginFolder(PathBuf),
    /// The path holds a `%`, which the task scheduler reads as a variable.
    #[error(
        "the path {} holds a '%', which the task scheduler would replace: rename the \
         folder", .0.display()
    )]
    PercentInPath(PathBuf),
    /// A start was refused, or the task could not be written, and the task written
    /// before could not be removed.
    #[error(
        "{refusal}. The task that starts the program at logon could not be removed \
         either ({source}): remove it in the Task Scheduler"
    )]
    TaskNotRemoved {
        /// Why the program is not to be started.
        refusal: Box<PlatformError>,
        /// Why the task is still there.
        source: Box<PlatformError>,
    },
    /// The path of the executable has no folder.
    #[error("the folder of the program cannot be told from {}", .0.display())]
    NoProgramFolder(PathBuf),
}

/// Turns what the system said while doing `action` into a [`PlatformError`].
pub(crate) fn system(action: &'static str) -> impl FnOnce(io::Error) -> PlatformError {
    move |source| PlatformError::System { action, source }
}
