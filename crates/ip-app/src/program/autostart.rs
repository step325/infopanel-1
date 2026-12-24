//! The start with Windows (`ConfigModel.cs:370-409`): the task follows the settings when
//! they are loaded and when they change, and at every start a program that others can
//! change loses it first (`PIANO.md`, "Programma elevato", point 2).

use std::sync::Arc;
use std::time::Instant;

use ip_model::Settings;
use ip_ui::{AppState, Warning};

use super::online::{Answer, Reply};
use super::{Program, SOURCE};
use crate::autostart::StartupTask;
use crate::latest::Latest;

/// The title of what is said of the task.
const TITLE: &str = "Run on startup";

/// Whether to have the task, and its delay in seconds.
type Wanted = (bool, i32);

fn failed(reply: &Reply, why: String) {
    reply.send(Answer::Failed(TITLE, why));
}

/// The one worker of the task, so that what was asked last is what stays
/// (`ConfigModel.cs:372`). Before the first thing it is asked, it removes the task of a
/// program that is not protected, and then leaves it removed.
pub(super) fn startup_task(task: Arc<dyn StartupTask>, reply: Reply) -> Latest<Wanted> {
    let mut judged = false;
    Latest::new(move |(enabled, delay): Wanted| {
        if !std::mem::replace(&mut judged, true) {
            match task.revoke_unless_protected() {
                Ok(Some(why)) => return reply.send(Answer::Revoked(why)),
                Ok(None) => {}
                Err(why) => failed(&reply, why),
            }
        }
        if enabled {
            if let Err(why) = task.enable(delay) {
                reply.send(Answer::Refused(why));
            }
        } else if let Err(why) = task.disable() {
            failed(&reply, why);
        }
    })
}

fn wanted(settings: &Settings) -> Wanted {
    (settings.ui.auto_start, settings.ui.auto_start_delay)
}

impl Program {
    /// Has the task be what the settings ask, when that is not what was last asked.
    pub(super) fn autostart(&mut self, settings: &Settings) {
        let Some(task) = &self.startup else {
            return;
        };
        let wanted = wanted(settings);
        if self.autostart_asked.replace(wanted) == Some(wanted) {
            return;
        }
        if let Err(error) = task.ask(wanted) {
            failed(&self.reply(), error.to_string());
        }
    }

    /// The task could not be made: the switch goes off, so that it says what there is
    /// and the next start does not try again, and a task left from before goes with it.
    pub(super) fn startup_refused(&mut self, state: &mut AppState, why: &str) {
        state.settings.ui.auto_start = false;
        self.settings_save.touch(Instant::now());
        self.autostart(&state.settings);
        self.failed(state, TITLE, why);
    }

    /// The task was removed: the switch goes off with it, and the user is told why.
    pub(super) fn startup_revoked(&mut self, state: &mut AppState, why: String) {
        state.settings.ui.auto_start = false;
        self.autostart_asked = Some(wanted(&state.settings));
        self.settings_save.touch(Instant::now());
        let said = format!("start with Windows removed: {why}");
        self.log.warning(SOURCE, &said);
        state.warn(Warning::StartupRemoved(why));
    }
}
