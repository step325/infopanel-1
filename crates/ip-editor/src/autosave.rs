//! The automatic copy of unsaved changes, and the offer to restore it
//! (`ConfigModel.cs`, `DisplayItems.xaml.cs`).

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ip_model::{DisplayItems, EditorSettings, read_display_items};
use ip_store::{DataDir, Store, StoreError};

use crate::EditorError;
use crate::session::EditSession;

/// What the settings say about the automatic copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutosaveRules {
    /// The copy is made.
    pub enabled: bool,
    /// How long after the last change.
    pub idle: Duration,
}

impl From<&EditorSettings> for AutosaveRules {
    fn from(settings: &EditorSettings) -> Self {
        let seconds = settings.autosave_idle_seconds.clamp(1, 60);
        Self {
            enabled: settings.autosave_enabled,
            idle: Duration::from_secs(seconds.unsigned_abs().into()),
        }
    }
}

/// What the editor shows about the copy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AutosaveState {
    /// Nothing to say.
    #[default]
    Idle,
    /// Changes are waiting for the idle time.
    Pending,
    /// The copy holds the present list.
    Saved,
}

#[derive(Debug, Default)]
pub(crate) struct Autosave {
    state: AutosaveState,
    /// The revision of the list last looked at.
    seen: u64,
    /// When the wait began.
    since: Option<Instant>,
    /// The user was already asked about a copy left behind.
    offered: bool,
}

fn remove(path: &Path) -> Result<(), StoreError> {
    match std::fs::remove_file(path) {
        Err(source) if source.kind() != io::ErrorKind::NotFound => Err(StoreError::Io {
            action: "remove",
            path: path.to_path_buf(),
            source,
        }),
        _ => Ok(()),
    }
}

impl EditSession {
    /// What the editor shows about the copy.
    pub fn autosave_state(&self) -> AutosaveState {
        self.autosave.state
    }

    /// Marks the list as the file or the copy holds it.
    fn rest(&mut self, state: AutosaveState) {
        self.autosave.state = state;
        self.autosave.seen = self.revision;
    }

    pub(crate) fn settle(&mut self) {
        self.dirty = false;
        self.rest(AutosaveState::Idle);
    }

    /// Starts the wait after a change, or when the copy is switched on over changes
    /// not yet copied.
    fn watch(&mut self, rules: AutosaveRules, now: Instant) {
        let changed = self.autosave.seen != self.revision;
        if changed {
            self.autosave.seen = self.revision;
        }
        if !rules.enabled || !self.dirty {
            self.autosave.state = AutosaveState::Idle;
        } else if changed || self.autosave.state == AutosaveState::Idle {
            self.autosave.state = AutosaveState::Pending;
            self.autosave.since = Some(now);
        }
    }

    /// To be called regularly: writes the copy once the list has been left alone for
    /// the idle time, and says whether it did. A failed write is tried again after
    /// another idle time.
    pub fn tick(
        &mut self,
        store: &Store,
        rules: AutosaveRules,
        now: Instant,
    ) -> Result<bool, EditorError> {
        self.watch(rules, now);
        let waited = |since| now.saturating_duration_since(since) >= rules.idle;
        let due = self.autosave.state == AutosaveState::Pending
            && self.autosave.since.is_some_and(waited);
        if !due {
            return Ok(false);
        }
        self.autosave.since = Some(now);
        // The same place as `DataDir::autosave_items`, written as safely as the file.
        let copies = Store::new(DataDir::new(store.dir().root().join("autosave")));
        copies.save_items(&self.profile.guid, &self.document())?;
        self.autosave.state = AutosaveState::Saved;
        Ok(true)
    }

    fn copy_path(&self, store: &Store) -> PathBuf {
        store.dir().autosave_items(&self.profile.guid)
    }

    /// The copy left on disk, if it holds any item.
    fn left_behind(&self, store: &Store) -> Result<Option<DisplayItems>, EditorError> {
        let path = self.copy_path(store);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                let action = "read";
                return Err(StoreError::Io {
                    action,
                    path,
                    source,
                }
                .into());
            }
        };
        let list = read_display_items(&bytes)
            .map_err(|source| EditorError::DamagedCopy { path, source })?;
        Ok((!list.items.is_empty()).then_some(list))
    }

    /// Whether to ask the user to restore a copy: once for a session, and not over
    /// changes already in memory. A damaged copy is an error, given once too; after a
    /// failure of the disk the question can be asked again.
    pub fn offers_restore(&mut self, store: &Store) -> Result<bool, EditorError> {
        if self.autosave.offered {
            return Ok(false);
        }
        if self.dirty {
            self.autosave.offered = true;
            return Ok(false);
        }
        let found = self.left_behind(store);
        self.autosave.offered = matches!(found, Ok(Some(_)) | Err(EditorError::DamagedCopy { .. }));
        Ok(found?.is_some())
    }

    /// Lets [`EditSession::offers_restore`] ask once more.
    pub(crate) fn offer_again(&mut self) {
        self.autosave.offered = false;
    }

    /// Takes the copy in the place of the list, as an unsaved change without history;
    /// false if there is nothing to take.
    pub fn restore_autosave(&mut self, store: &Store) -> Result<bool, EditorError> {
        let Some(list) = self.left_behind(store)? else {
            return Ok(false);
        };
        self.replace_list(list);
        self.rest(AutosaveState::Saved);
        Ok(true)
    }

    /// Deletes the copy.
    pub fn discard_autosave(&self, store: &Store) -> Result<(), EditorError> {
        let path = self.copy_path(store);
        remove(&path)?;
        remove(&path.with_extension("xml.bak"))?;
        Ok(())
    }
}
