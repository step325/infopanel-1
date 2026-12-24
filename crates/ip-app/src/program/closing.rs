//! The end of the program (CFG-05, CFG-53): what is left to save, the files of no
//! profile moved to the trash, and the services stopped.

use std::sync::PoisonError;
use std::time::Duration;

use ip_editor::AutosaveState;
use ip_store::{Prune, Store};
use ip_ui::AppState;

use super::{Program, SOURCE};
use crate::AppError;
use crate::panels::SUSPEND_LIMIT;

/// For the drawing thread and the last task of the start with Windows to end.
const STOP_LIMIT: Duration = Duration::from_secs(5);
/// The same when the session ends, which Windows does not let wait.
const ENDING_LIMIT: Duration = Duration::from_secs(1);

/// The orphans of the data folder go to the trash, unless some list is not saved: its
/// pictures would look unused.
fn prune(program: &Program, state: &AppState) {
    let unsaved = state
        .sessions
        .values()
        .any(|session| session.is_dirty() && session.autosave_state() != AutosaveState::Saved);
    if unsaved {
        let why = "some changes are not saved";
        program
            .log
            .info(SOURCE, &format!("unused files kept: {why}"));
        return;
    }
    program.prune_store(&state.store);
}

impl Program {
    fn prune_store(&self, store: &Store) {
        match store.prune() {
            Ok(Prune::Done(report)) => {
                let (moved, failed) = (report.moved.len(), report.failed.len());
                if moved + failed > 0 {
                    let said = format!("{moved} unused files in the trash, {failed} not moved");
                    self.log.info(SOURCE, &said);
                }
            }
            Ok(Prune::Skipped(why)) => {
                self.log
                    .info(SOURCE, &format!("unused files kept: {why:?}"));
            }
            Err(error) => {
                let said = format!("unused files not moved: {error}");
                self.log.warning(SOURCE, &said);
            }
        }
    }

    /// Saves and stops everything; once.
    pub(super) fn close(&mut self, state: &AppState) {
        if self.finished {
            return;
        }
        self.log.info(SOURCE, "ending");
        // From here on another start gets no answer: it waits, and takes this one's
        // place.
        self.inbox = None;
        if self.to_be_written(&state.settings)
            && let Err(error) = state.store.save_settings(&state.settings)
        {
            self.leave_error(error.into());
        }
        if self.places.due.pending() {
            match self.places.write(&state.store, &state.profiles) {
                Ok(None) => {}
                // Nobody is left to tell but the log.
                Ok(Some(warning)) => {
                    let said = format!("the list of profiles was not whole: {warning:?}");
                    self.log.warning(SOURCE, &said);
                }
                Err(error) => self.leave_error(error.into()),
            }
        }
        // The files of no profile can wait for another run; the session cannot.
        if !self.system.ending {
            prune(self, state);
        }
        self.stop();
        self.finished = true;
    }

    fn leave_error(&mut self, error: AppError) {
        self.log.error(SOURCE, &error.to_string());
        let mut ended = self.ended.lock().unwrap_or_else(PoisonError::into_inner);
        ended.get_or_insert(error);
    }

    /// Closes the windows and stops the threads, then answers the end of the session
    /// if it was waiting and removes the icon.
    pub(super) fn stop(&mut self) {
        self.inbox = None;
        let (panels, limit) = if self.system.ending {
            (SUSPEND_LIMIT, ENDING_LIMIT)
        } else {
            (ip_panels::turing_serial::STOP_LIMIT, STOP_LIMIT)
        };
        // Before the drawing, which feeds them.
        self.system.web.stop();
        self.panels.shutdown(panels);
        // Their hosts leave within a limit, and no other is started.
        self.plugins.close();
        if let Some(windows) = self.windows.take() {
            windows.shutdown();
        }
        if let Err(error) = self.drawing.stop(limit) {
            self.log.warning(SOURCE, &error.to_string());
        }
        if let Some(sources) = self.sources.take() {
            sources.stop(&self.log);
        }
        // Ending now would lose what the user has just asked of it.
        if self
            .startup
            .as_ref()
            .is_some_and(|task| !task.settle(limit))
        {
            let why = "the task of the start with Windows is still being changed";
            self.log.warning(SOURCE, why);
        }
        if let Some(error) = self.system.stop() {
            self.log.warning(SOURCE, &error.to_string());
        }
    }
}
