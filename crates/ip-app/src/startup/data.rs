//! The data folder as the program writes it. Where the program is elevated, that is on
//! Windows, nothing is written, moved or removed there through a link, and a refusal
//! stops the start with what to do.

use std::time::Duration;

use ip_platform::AppFolders;
use ip_store::{DataDir, FirstRun, Store, StoreError, first_run};

use super::SOURCE;
use crate::AppError;
use crate::logging::Log;

/// How long what was pruned stays in the trash (`PIANO.md`).
const TRASH_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The data folder, strict where the program is elevated, and then held to where it led
/// when its place was judged.
fn data_dir(folders: &AppFolders) -> Result<DataDir, StoreError> {
    let root = folders.data.clone();
    match &folders.data_leads {
        Some(led) => DataDir::strict_at(root, led),
        // Folders made by hand, not judged: strict all the same where elevated.
        None if folders.protected_plugins => Ok(DataDir::strict(root)),
        None => Ok(DataDir::new(root)),
    }
}

/// The store of the data folder, first filled with a copy of that of the C# program if
/// it does not exist. To be called before anything is written there, logs included.
pub fn open_store(folders: &AppFolders) -> Result<(Store, FirstRun), AppError> {
    let data = data_dir(folders)?;
    let first = first_run(&data, &folders.original)?;
    Ok((Store::new(data), first))
}

/// A link met stops the program; anything else is told and left for another start.
fn told<T>(done: Result<T, StoreError>, what: &str, log: &Log) -> Result<Option<T>, AppError> {
    match done {
        Ok(done) => Ok(Some(done)),
        Err(refused @ StoreError::LinkInTheWay(_)) => Err(refused.into()),
        Err(error) => {
            log.warning(SOURCE, &format!("{what}: {error}"));
            Ok(None)
        }
    }
}

/// Removes what an interrupted save left and the old trash. Only for the one instance.
pub(crate) fn tidy(store: &Store, log: &Log) -> Result<(), AppError> {
    let removed = told(store.remove_leftovers(), "leftover files not removed", log)?;
    if let Some(removed) = removed.filter(|&removed| removed > 0) {
        log.info(SOURCE, &format!("{removed} leftover files removed"));
    }
    told(store.empty_trash(TRASH_AGE), "old trash not removed", log)?;
    Ok(())
}
