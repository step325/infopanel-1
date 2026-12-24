//! The start with Windows behind the program, with a task the test makes up (12-35,
//! UI-15, CFG-10). The nearest tests are those of `ip-platform` on the task and on its
//! refusals, neither of which has the settings or the user behind it.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use common::{Scratch, logged, wiring};
use egui_kittest::kittest::Queryable;
use ip_app::StartupTask;
use ip_app::app::Wiring;
use ip_model::{Settings, write_settings};
use ip_ui::{Page, Warning};
use windows_fake::{LIMIT, alone, frame, play, until};

/// A scheduled task as the test says, noting what it is asked.
#[derive(Debug, Clone, Default)]
struct Task {
    asked: Arc<Mutex<Vec<String>>>,
    /// Why this program is not protected; the task there is then removed.
    unprotected: Option<String>,
    /// Why the task cannot be written.
    refused: Option<String>,
}

impl Task {
    fn note(&self, what: String) {
        self.asked.lock().unwrap().push(what);
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl StartupTask for Task {
    fn enable(&self, delay_seconds: i32) -> Result<(), String> {
        self.note(format!("enable {delay_seconds}"));
        self.refused.clone().map_or(Ok(()), Err)
    }

    fn disable(&self) -> Result<(), String> {
        self.note("disable".to_owned());
        Ok(())
    }

    fn revoke_unless_protected(&self) -> Result<Option<String>, String> {
        self.note("revoke".to_owned());
        Ok(self.unprotected.clone())
    }
}

/// The demo data with "Run on startup" as `on`, and `task` for the scheduler.
fn program(scratch: &Scratch, task: &Task, on: bool) -> Wiring {
    let mut wiring = wiring(scratch);
    let mut settings = Settings::default();
    settings.ui.auto_start = on;
    let file = scratch.path().join("data/settings.xml");
    fs::write(file, write_settings(&settings)).unwrap();
    wiring.startup = Some(Arc::new(task.clone()));
    wiring
}

fn settings_file(scratch: &Scratch) -> String {
    let file = scratch.path().join("data/settings.xml");
    fs::read_to_string(file).unwrap_or_default()
}

/// A task of a program that others can change is removed at every start, the switch goes
/// off, and the user is told why.
#[test]
fn an_unprotected_program_loses_its_task_and_its_switch_at_the_start() {
    let _turn = alone();
    let scratch = Scratch::new();
    let task = Task {
        unprotected: Some("others can write in it".to_owned()),
        ..Task::default()
    };
    let wiring = program(&scratch, &task, true);
    play(&wiring, |window, _| {
        until(window, "still on", |state| !state.settings.ui.auto_start);
        let why = Warning::StartupRemoved("others can write in it".to_owned());
        until(window, "not told", |state| {
            state.pending_warnings().contains(&why)
        });
        until(window, "not saved", |_| {
            settings_file(&scratch).contains("<AutoStart>false</AutoStart>")
        });
        assert_eq!(task.asked(), ["revoke"], "nothing written after");
    });
    let log = logged(&scratch.path().join("data/logs"));
    assert!(log.contains("others can write in it"), "{log}");
}

/// What the settings ask is done when they are loaded and when they change, after the
/// task has been judged; a refusal is shown with its own words and the switch goes off,
/// as there is no task, so that the next start does not try again.
#[test]
fn the_task_follows_the_settings_and_a_refusal_is_shown() {
    let _turn = alone();
    let scratch = Scratch::new();
    let task = Task {
        refused: Some("copy the folder under Program Files".to_owned()),
        ..Task::default()
    };
    let wiring = program(&scratch, &task, false);
    play(&wiring, |window, _| {
        until(window, "not asked", |_| task.asked().len() == 2);
        assert_eq!(task.asked(), ["revoke", "disable"]);
        window.state_mut().state_mut().go_to(Page::Settings);
        window.run_steps(3);
        window.get_by_label("Run on startup").click();
        until(window, "not registered", |_| task.asked().len() == 3);
        assert_eq!(task.asked()[2], "enable 5");
        // Frame by frame: the harness counts a quarter of a second for each, and a
        // notice leaves after ten.
        let started = Instant::now();
        while window
            .query_all_by_label_contains("under Program Files")
            .count()
            == 0
        {
            assert!(started.elapsed() < LIMIT, "the refusal is not shown");
            frame(window);
        }
        until(window, "still on", |state| !state.settings.ui.auto_start);
        until(window, "not removed", |_| task.asked().len() == 4);
        assert_eq!(task.asked()[3], "disable");
    });
    assert!(settings_file(&scratch).contains("<AutoStart>false</AutoStart>"));
    play(&wiring, |window, _| {
        until(window, "not asked", |_| task.asked().len() == 6);
        assert_eq!(task.asked()[4..], ["revoke", "disable"]);
    });
}
