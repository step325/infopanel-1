//! Messages of a few seconds, warnings to acknowledge and the errors of the interface.

use std::path::PathBuf;
use std::time::Duration;

use ip_store::Loaded;

use crate::text::dialogs;

/// How a message looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// Something was done.
    Success,
    /// Something is worth knowing.
    Info,
    /// Something failed.
    Error,
}

/// A message shown for a few seconds at the corner of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// How it looks.
    pub kind: NoticeKind,
    /// First line.
    pub title: String,
    /// The rest.
    pub message: String,
    /// How long it stays.
    pub duration: Duration,
}

impl Notice {
    fn new(kind: NoticeKind, title: &str, message: impl Into<String>, seconds: u64) -> Self {
        Self {
            kind,
            title: title.to_owned(),
            message: message.into(),
            duration: Duration::from_secs(seconds),
        }
    }

    /// Something was done.
    pub fn success(title: &str, message: impl Into<String>) -> Self {
        Self::new(NoticeKind::Success, title, message, 3)
    }

    /// Something is worth knowing.
    pub fn info(title: &str, message: impl Into<String>) -> Self {
        Self::new(NoticeKind::Info, title, message, 5)
    }

    /// Something failed; it stays longer.
    pub fn error(title: &str, message: impl Into<String>) -> Self {
        Self::new(NoticeKind::Error, title, message, 10)
    }
}

/// What the user has to acknowledge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// A file was damaged or missing and its backup took its place.
    Restored {
        /// Which file, as named to the user.
        file: String,
        /// Where the damaged one went, if there was one.
        damaged: Option<PathBuf>,
    },
    /// A file is damaged and there is no usable backup.
    Damaged {
        /// Which file.
        file: String,
        /// Where it is kept.
        aside: PathBuf,
    },
    /// A damaged copy of the list of profiles stops the cleanup until it is dismissed
    /// (`PruneSkip::DamagedListKept`).
    DamagedList(PathBuf),
    /// The task of the start with Windows was removed, with why: the program may not be
    /// started unasked with the rights of an administrator.
    StartupRemoved(String),
}

impl Warning {
    /// The warning that what loading gave calls for, if any.
    pub fn from_loaded<T>(file: &str, loaded: &Loaded<T>) -> Option<Self> {
        let file = file.to_owned();
        match loaded {
            Loaded::Missing | Loaded::Read(_) => None,
            Loaded::Restored { damaged, .. } => Some(Self::Restored {
                file,
                damaged: damaged.clone(),
            }),
            Loaded::Damaged { aside, .. } => Some(Self::Damaged {
                file,
                aside: aside.clone(),
            }),
        }
    }

    /// The text of the dialog.
    pub(crate) fn message(&self) -> String {
        match self {
            Self::Restored { file, damaged } => dialogs::restored(file, damaged.as_deref()),
            Self::Damaged { file, aside } => dialogs::damaged(file, aside),
            Self::DamagedList(copy) => dialogs::damaged_list(copy),
            Self::StartupRemoved(why) => dialogs::startup_removed(why),
        }
    }
}

/// Why something the user asked for was not done.
#[derive(Debug, thiserror::Error)]
pub enum UiError {
    /// The last profile cannot be deleted.
    #[error("{}", dialogs::LAST_PROFILE)]
    LastProfile,
    /// The profile is no longer in the list.
    #[error("{}", dialogs::NO_SUCH_PROFILE)]
    NoSuchProfile,
    /// Reading or writing the data folder.
    #[error(transparent)]
    Store(#[from] ip_store::StoreError),
    /// The editing session of a profile.
    #[error(transparent)]
    Editor(#[from] ip_editor::EditorError),
    /// The window could not be opened.
    #[error("{}: {reason}", dialogs::NO_WINDOW)]
    Window {
        /// What the system said.
        reason: String,
    },
}
