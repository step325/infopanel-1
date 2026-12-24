//! Reading a file and, when it cannot be used, its backup.

use std::path::{Path, PathBuf};

use ip_model::ModelError;

use crate::aside::{aside_name, kept_aside, set_aside};
use crate::atomic::{backup_of, keep_date, read_optional, replace};
use crate::{DataDir, StoreError};

/// Why a file cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Damage {
    /// Not a document of its kind.
    Unreadable(ModelError),
    /// A list of profiles with none.
    NoProfiles,
    /// It was set aside earlier, and nothing has been saved in its place.
    Earlier,
}

/// What reading a file gave. Only [`Loaded::Missing`] means there is nothing yet.
#[derive(Debug, Clone, PartialEq)]
pub enum Loaded<T> {
    /// No file, no backup, no damaged copy.
    Missing,
    /// The file.
    Read(T),
    /// The backup, put back in the place of the file.
    Restored {
        /// What the backup holds.
        value: T,
        /// Where the damaged file went; `None` if the file was only missing, which an
        /// empty damaged copy then records: the backup may lack the last changes.
        damaged: Option<PathBuf>,
    },
    /// A damaged file and no usable backup: the user has to be told.
    Damaged {
        /// Where the damaged file is kept.
        aside: PathBuf,
        /// What is wrong with it.
        damage: Damage,
    },
}

impl<T> Loaded<T> {
    /// What was read, from the file or from its backup.
    pub fn value(self) -> Option<T> {
        match self {
            Self::Read(value) | Self::Restored { value, .. } => Some(value),
            Self::Missing | Self::Damaged { .. } => None,
        }
    }
}

/// What a look at a file gave: nothing was moved nor written.
#[derive(Debug, Clone, PartialEq)]
pub enum Peeked<T> {
    /// No file, no backup, no damaged copy.
    Missing,
    /// The file.
    Read(T),
    /// The backup, the file being damaged or gone.
    Backup(T),
    /// The file is damaged, now or earlier, and there is no usable backup.
    Damaged(Damage),
}

/// Reads `path`, else its backup, for who does not hold the data folder.
pub(crate) fn peek<T>(
    path: &Path,
    parse: impl Fn(&[u8]) -> Result<T, Damage>,
) -> Result<Peeked<T>, StoreError> {
    let damage = match read_optional(path)? {
        Some(bytes) => match parse(&bytes) {
            Ok(value) => return Ok(Peeked::Read(value)),
            Err(damage) => Some(damage),
        },
        None => None,
    };
    let backup = read_optional(&backup_of(path))?;
    if let Some(value) = backup.and_then(|bytes| parse(&bytes).ok()) {
        return Ok(Peeked::Backup(value));
    }
    Ok(match damage {
        Some(damage) => Peeked::Damaged(damage),
        None => kept_aside(path)?.map_or(Peeked::Missing, |_| Peeked::Damaged(Damage::Earlier)),
    })
}

/// The backup, if it is usable, once copied over the file. A file that was `gone` leaves
/// no damaged copy of itself, so an empty one is made, which stops the pruning.
fn restore<T>(
    dir: &DataDir,
    path: &Path,
    gone: bool,
    parse: &impl Fn(&[u8]) -> Result<T, Damage>,
) -> Result<Option<T>, StoreError> {
    // A backup that leads elsewhere would be copied from there.
    dir.check_no_link(&backup_of(path))?;
    let Some(bytes) = read_optional(&backup_of(path))? else {
        return Ok(None);
    };
    let Ok(value) = parse(&bytes) else {
        return Ok(None);
    };
    // Before the file is back, so that a stop between the two leaves no trusted file.
    if gone {
        replace(dir, &aside_name(path), b"")?;
    }
    replace(dir, path, &bytes)?;
    keep_date(&backup_of(path), path);
    Ok(Some(value))
}

/// Reads `path`. An error means the system failed, and nothing has been moved.
pub(crate) fn load<T>(
    dir: &DataDir,
    path: &Path,
    parse: impl Fn(&[u8]) -> Result<T, Damage>,
) -> Result<Loaded<T>, StoreError> {
    let damage = match read_optional(path)? {
        Some(bytes) => match parse(&bytes) {
            Ok(value) => return Ok(Loaded::Read(value)),
            Err(damage) => Some(damage),
        },
        None => None,
    };
    let aside = match &damage {
        Some(_) => Some(set_aside(dir, path)?),
        None => None,
    };
    if let Some(value) = restore(dir, path, damage.is_none(), &parse)? {
        return Ok(Loaded::Restored {
            value,
            damaged: aside,
        });
    }
    Ok(match (aside, damage) {
        (Some(aside), Some(damage)) => Loaded::Damaged { aside, damage },
        _ => kept_aside(path)?.map_or(Loaded::Missing, |aside| Loaded::Damaged {
            aside,
            damage: Damage::Earlier,
        }),
    })
}
