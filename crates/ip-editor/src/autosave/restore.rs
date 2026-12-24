//! The copy left behind: whether to offer it, taking it and deleting it.

use std::io;
use std::path::{Path, PathBuf};

use ip_model::{DisplayItems, read_display_items};
use ip_store::{Store, StoreError};

use super::AutosaveState;
use crate::EditorError;
use crate::session::EditSession;

/// Which copy there is to restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyOffered {
    /// The last one written.
    Latest,
    /// The one before it, because the last one cannot be read: the user has to be told.
    Previous,
}

fn failed(action: &'static str, path: &Path, source: io::Error) -> EditorError {
    let path = path.to_path_buf();
    StoreError::Io {
        action,
        path,
        source,
    }
    .into()
}

fn remove(path: &Path) -> Result<(), EditorError> {
    match std::fs::remove_file(path) {
        Err(source) if source.kind() != io::ErrorKind::NotFound => {
            Err(failed("remove", path, source))
        }
        _ => Ok(()),
    }
}

/// The list in a copy; `None` when there is no file.
fn read_copy(path: &Path) -> Result<Option<DisplayItems>, EditorError> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(failed("read", path, source)),
    };
    let damaged = |source| EditorError::DamagedCopy {
        path: path.to_path_buf(),
        source,
    };
    read_display_items(&bytes).map(Some).map_err(damaged)
}

/// Where the version written before this one is kept.
fn previous_of(path: &Path) -> PathBuf {
    path.with_extension("xml.bak")
}

/// The copy left on disk, if it holds any item: the one before it when the last one
/// cannot be read.
fn left_behind(path: &Path) -> Result<Option<(DisplayItems, CopyOffered)>, EditorError> {
    let held = |list: &DisplayItems| !list.items.is_empty();
    let damaged = match read_copy(path) {
        Ok(found) => return Ok(found.filter(held).map(|list| (list, CopyOffered::Latest))),
        Err(damaged @ EditorError::DamagedCopy { .. }) => damaged,
        Err(other) => return Err(other),
    };
    match read_copy(&previous_of(path)) {
        Ok(Some(list)) if held(&list) => Ok(Some((list, CopyOffered::Previous))),
        Err(other @ EditorError::Store(_)) => Err(other),
        _ => Err(damaged),
    }
}

impl EditSession {
    fn copy_path(&self, store: &Store) -> PathBuf {
        store.dir().autosave_items(&self.profile.guid)
    }

    /// Whether to ask the user to restore a copy, and which one: once for a session, and
    /// not over changes already in memory. A copy with nothing readable before it is an
    /// error, given once too; after a failure of the disk the question can be asked
    /// again, also over changes made meanwhile. Until a copy offered, or not read, has
    /// its answer, the automatic copy is not written.
    pub fn offers_restore(&mut self, store: &Store) -> Result<Option<CopyOffered>, EditorError> {
        if self.autosave.offered {
            return Ok(None);
        }
        if self.dirty && !self.autosave.unexamined {
            self.autosave.offered = true;
            return Ok(None);
        }
        let found = left_behind(&self.copy_path(store));
        self.autosave.offered = matches!(found, Ok(Some(_)) | Err(EditorError::DamagedCopy { .. }));
        self.autosave.unexamined = matches!(found, Ok(Some(_)) | Err(EditorError::Store(_)));
        Ok(found?.map(|(_, which)| which))
    }

    /// Whether the list on disk was written after the copy offered, which would then
    /// replace newer work with older. Read from the dates of the two files, so that it
    /// holds also after a restart, also for a file put back from its backup, which keeps
    /// the date of that. While a copy could not be compared, it is not counted as old.
    pub fn saved_after_copy(&self, store: &Store, which: CopyOffered) -> bool {
        let copy = self.copy_path(store);
        let copy = match which {
            CopyOffered::Latest => copy,
            CopyOffered::Previous => previous_of(&copy),
        };
        let written = |path: &Path| std::fs::metadata(path).and_then(|file| file.modified());
        let list = store.dir().items(&self.profile.guid);
        let dates = written(&list).ok().zip(written(&copy).ok());
        !self.autosave.unanswered && dates.is_some_and(|(list, copy)| list > copy)
    }

    /// Notes that the file was replaced by its backup: a copy there may be newer.
    pub(crate) fn keep_copy(&mut self, store: &Store) {
        self.autosave.unanswered |= self.copy_path(store).exists();
    }

    /// Lets [`EditSession::offers_restore`] ask once more.
    pub(crate) fn offer_again(&mut self) {
        self.autosave.offered = false;
    }

    /// Takes the copy in the place of the list, as an unsaved change without history;
    /// false if there is nothing to take.
    pub fn restore_autosave(&mut self, store: &Store) -> Result<bool, EditorError> {
        let found = left_behind(&self.copy_path(store));
        // After a failure of the disk the copy waits still, and the question is asked
        // again.
        let failed = matches!(found, Err(EditorError::Store(_)));
        self.autosave.unexamined = failed;
        self.autosave.offered &= !failed;
        let found = found?;
        self.autosave.unanswered = false;
        let Some((list, which)) = found else {
            return Ok(false);
        };
        self.replace_list(list);
        // An older copy is not what the last file holds: it is written again.
        self.rest(match which {
            CopyOffered::Latest => AutosaveState::Saved,
            CopyOffered::Previous => AutosaveState::Idle,
        });
        Ok(true)
    }

    /// Deletes the copy, with the damaged ones set aside while writing it.
    pub fn discard_autosave(&mut self, store: &Store) -> Result<(), EditorError> {
        let removed = self.remove_copies(store);
        // An answer that had no effect leaves the question to be asked again.
        self.autosave.offered &= removed.is_ok() || !self.autosave.unexamined;
        removed?;
        self.autosave.unanswered = false;
        self.autosave.unexamined = false;
        Ok(())
    }

    fn remove_copies(&self, store: &Store) -> Result<(), EditorError> {
        let path = self.copy_path(store);
        remove(&path)?;
        remove(&previous_of(&path))?;
        store.remove_damaged_autosaves(&self.profile.guid)?;
        Ok(())
    }
}
