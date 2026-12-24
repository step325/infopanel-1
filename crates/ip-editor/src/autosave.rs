//! The automatic copy of unsaved changes (`ConfigModel.cs`, `DisplayItems.xaml.cs`);
//! the offer to restore it is in `restore`.

mod job;
mod restore;

use std::time::{Duration, Instant};

use ip_model::EditorSettings;
use ip_store::Store;

use crate::EditorError;
use crate::session::EditSession;
pub use job::AutosaveJob;
pub use restore::CopyOffered;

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
    pub(super) offered: bool,
    /// A copy older files cannot replace waits for an answer: going back to the file
    /// must not delete it.
    pub(crate) unanswered: bool,
    /// There may be a copy nobody has looked at: the disk did not give it, or the
    /// question about it has no answer. Nothing writes over it or deletes it.
    pub(crate) unexamined: bool,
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
        if !rules.enabled || !self.dirty || self.autosave.unexamined {
            self.autosave.state = AutosaveState::Idle;
        } else if changed || self.autosave.state == AutosaveState::Idle {
            self.autosave.state = AutosaveState::Pending;
            self.autosave.since = Some(now);
        }
    }

    /// To be called regularly: writes the copy once the list has been left alone for
    /// the idle time, and says whether it did. A failed write is tried again after
    /// another idle time. A caller that draws uses [`EditSession::due_autosave`]
    /// instead, and writes away from that thread.
    pub fn tick(
        &mut self,
        store: &Store,
        rules: AutosaveRules,
        now: Instant,
    ) -> Result<bool, EditorError> {
        let Some(job) = self.due_autosave(rules, now) else {
            return Ok(false);
        };
        job.write(store)?;
        self.autosaved(&job);
        Ok(true)
    }

    /// The copy that is due, if one is: to be written with [`AutosaveJob::write`] and
    /// then noted with [`EditSession::autosaved`]. It is handed out once; if it is never
    /// noted, another one is due after the idle time.
    pub fn due_autosave(&mut self, rules: AutosaveRules, now: Instant) -> Option<AutosaveJob> {
        self.watch(rules, now);
        let waited = |since| now.saturating_duration_since(since) >= rules.idle;
        let due = self.autosave.state == AutosaveState::Pending
            && self.autosave.since.is_some_and(waited);
        if !due {
            return None;
        }
        self.autosave.since = Some(now);
        Some(AutosaveJob {
            profile: self.profile.guid,
            document: self.document(),
            revision: self.revision,
        })
    }

    /// Notes that a copy was written. Changes made since it was taken still wait.
    pub fn autosaved(&mut self, job: &AutosaveJob) {
        // What an older file could not replace is gone: there is nothing left to protect.
        self.autosave.unanswered = false;
        if job.revision == self.revision && self.autosave.state == AutosaveState::Pending {
            self.autosave.state = AutosaveState::Saved;
        }
    }
}
