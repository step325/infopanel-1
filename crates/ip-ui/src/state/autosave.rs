//! The automatic copy, written on a thread of its own: writing waits for the disk and
//! would stop the interface.

use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use ip_editor::{AutosaveJob, AutosaveRules, AutosaveState, EditorError};
use ip_model::Guid;

use crate::text::dialogs;
use crate::{AppState, Notice};

/// How often a waiting copy is looked at.
const ROUND: Duration = Duration::from_millis(500);

type Written = (AutosaveJob, Result<(), EditorError>);

/// The last time a profile was written (`LastSaveText`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Saved {
    pub at: SystemTime,
    /// The automatic copy, not a save of the user.
    pub automatic: bool,
}

/// The one copy being written.
#[derive(Debug, Default)]
pub(crate) struct Writer {
    running: Option<JoinHandle<Written>>,
}

impl AppState {
    /// Waits for the copy being written, if any. Called before anything that reads,
    /// writes or deletes the files of the items.
    pub(crate) fn settle_autosave(&mut self) {
        let Some(running) = self.autosave.running.take() else {
            return;
        };
        // A panic of the thread cannot happen: nothing there panics.
        let Ok((job, written)) = running.join() else {
            return;
        };
        match written {
            Ok(()) => {
                let now = SystemTime::now();
                self.note_saved(job.profile(), now, true);
                if let Some(session) = self.sessions.get_mut(&job.profile()) {
                    session.autosaved(&job);
                }
            }
            Err(error) => {
                let notice = Notice::error(dialogs::AUTOSAVE_FAILED, error.to_string());
                self.notify(notice);
            }
        }
    }

    pub(crate) fn note_saved(&mut self, profile: Guid, at: SystemTime, automatic: bool) {
        self.saved.insert(profile, Saved { at, automatic });
    }

    fn start_due_copy(&mut self, rules: AutosaveRules, now: Instant) {
        // A session whose older copy waits for an answer gives none.
        let job = self
            .sessions
            .values_mut()
            .find_map(|session| session.due_autosave(rules, now));
        let Some(job) = job else {
            return;
        };
        let store = self.store.clone();
        let write = move || {
            let written = job.write(&store);
            (job, written)
        };
        match std::thread::Builder::new().spawn(write) {
            Ok(thread) => self.autosave.running = Some(thread),
            Err(error) => {
                let notice = Notice::error(dialogs::AUTOSAVE_FAILED, error.to_string());
                self.notify(notice);
            }
        }
    }

    /// Collects a finished copy and starts the one that is due. Gives how long until
    /// the next look, `None` if nothing is waiting.
    pub(crate) fn autosave_round(&mut self, now: Instant) -> Option<Duration> {
        let running = self.autosave.running.as_ref();
        if running.is_some_and(JoinHandle::is_finished) {
            self.settle_autosave();
        }
        if self.autosave.running.is_none() {
            let rules = AutosaveRules::from(&self.settings.editor);
            self.start_due_copy(rules, now);
        }
        let pending = self
            .sessions
            .values()
            .any(|session| session.autosave_state() == AutosaveState::Pending);
        (pending || self.autosave.running.is_some()).then_some(ROUND)
    }
}
