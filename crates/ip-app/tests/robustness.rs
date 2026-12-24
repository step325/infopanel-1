//! What goes wrong around a run of the program: the nearest tests are those of
//! `run.rs`, where every file can be read and written.

#![allow(clippy::unwrap_used)]

mod common;
mod windows_fake;

use std::fs;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use common::{DEMO, OTHER, Scratch, add_profile, files, logged, wiring};
use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::session::Event;
use ip_overlay::{OverlayEvent, Placed};
use ip_store::{DataDir, Store, fresh_settings};
use windows_fake::{LIMIT, Seen, fake_windows};

fn until(what: &str, mut found: impl FnMut() -> bool) {
    let started = Instant::now();
    while !found() {
        assert!(started.elapsed() < LIMIT, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn program_panels_on(scratch: &Scratch) {
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    let mut settings = fresh_settings();
    settings.program_specific_panels_enabled = true;
    store.save_settings(&settings).unwrap();
}

/// Ends the program when dropped, also by a panic of the script.
struct Quit(Sender<Event>);

impl Drop for Quit {
    fn drop(&mut self) {
        drop(self.0.send(Event::Quit));
    }
}

/// Runs the program with `script` playing the user, then asks it to end. A script that
/// panics fails the test instead of leaving the program running.
fn run(wiring: &Wiring, script: impl FnOnce(Seen) + Send + 'static) {
    let events = channel();
    let quit = Quit(events.0.clone());
    let (done, finished) = channel();
    let windows = move |seen: Seen| {
        let _quit = quit;
        script(seen);
        done.send(()).unwrap();
    };
    run_window(wiring, events, fake_windows(windows)).unwrap();
    let finished = finished.recv_timeout(LIMIT);
    assert!(
        finished.is_ok(),
        "the script did not end: see its panic above"
    );
}

const BOUND: &str = "<TriggerProcessNames>game.exe</TriggerProcessNames>";

/// `ConfigModel.Profiles_CollectionChanged` and `ForegroundAppMonitor.ApplyVisibility`.
#[test]
fn with_program_panels_on_a_profile_bound_to_a_program_is_not_shown() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    program_panels_on(&scratch);
    add_profile(&scratch.path().join("data"), "Game", BOUND);
    run(&wiring, |seen| {
        assert_eq!(seen.opened().0, DEMO);
        seen.nothing_else_opens(Duration::from_millis(500));
    });
    let log = logged(&wiring.folders.logs);
    assert!(log.contains("\"Game\" waits for its program"), "{log}");
}

#[test]
fn a_profile_that_cannot_be_read_leaves_the_others_shown() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    add_profile(&data, "Broken", "");
    // A folder where the file of the elements should be cannot be read.
    let items = data.join("profiles").join(format!("{OTHER}.xml"));
    fs::create_dir_all(&items).unwrap();
    run(&wiring, |seen| {
        assert_eq!(seen.opened().0, DEMO);
        seen.nothing_else_opens(Duration::from_millis(500));
    });
    assert!(items.is_dir(), "nothing is saved in its place");
    let log = logged(&wiring.folders.logs);
    assert!(log.contains("\"Broken\" is left out"), "{log}");
}

/// A program where the first save of the profiles fails; `after` runs once the folder
/// can be written again, and says when the script may end the program.
fn failing_save(after: impl FnOnce(&dyn Fn() -> bool) + Send + 'static) -> String {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    // The backup cannot be written over a folder with something in it, so the save
    // fails. An empty one is replaced by Wine.
    let blocked = data.join("profiles.xml.bak");
    fs::create_dir_all(blocked.join("taken")).unwrap();
    let (list, logs) = (data.join("profiles.xml"), wiring.folders.logs.clone());
    let read = list.clone();
    run(&wiring, move |seen| {
        seen.opened();
        seen.tell(OverlayEvent::Moved(Placed {
            target_window: None,
            window_x: 777,
            window_y: 45,
        }));
        until("the save did not fail", || {
            logged(&logs).contains("profiles not saved")
        });
        fs::remove_dir_all(&blocked).unwrap();
        after(&|| fs::read_to_string(&read).unwrap().contains("<WindowX>777<"));
    });
    fs::read_to_string(list).unwrap()
}

#[test]
fn a_save_that_failed_is_tried_again_at_the_end() {
    let list = failing_save(|_| {});
    assert!(list.contains("<WindowX>777<"), "{list}");
}

#[test]
fn a_save_that_failed_is_tried_again_while_running() {
    failing_save(|saved| until("not saved again", saved));
}

/// `settings.xml` damaged: the settings of the run are made up, and are not put where
/// the damaged file was.
#[test]
fn settings_made_up_for_a_damaged_file_are_not_written_at_the_end() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let data = scratch.path().join("data");
    fs::write(data.join("settings.xml"), b"<broken").unwrap();
    for _ in 0..2 {
        run(&wiring, |seen| {
            seen.opened();
        });
        assert!(!data.join("settings.xml").exists());
    }
    let kept = files(&data);
    assert!(kept.iter().any(|(_, bytes)| bytes == b"<broken"));
    let log = logged(&wiring.folders.logs);
    assert_eq!(log.matches("settings.xml is damaged").count(), 2, "{log}");
}

#[test]
fn only_profiles_bound_to_programs_leave_nothing_to_show() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    program_panels_on(&scratch);
    let list = scratch.path().join("data/profiles.xml");
    let text = fs::read_to_string(&list).unwrap();
    let bound = format!("{BOUND}</Profile>");
    fs::write(list, text.replace("</Profile>", &bound)).unwrap();
    // Never called when nothing is to be shown; else it ends the program.
    let events = channel();
    let quit = Quit(events.0.clone());
    let windows = move |seen: Seen| {
        let _quit = quit;
        seen.opened();
    };
    let error = run_window(&wiring, events, fake_windows(windows)).unwrap_err();
    assert!(!matches!(error, AppError::NoActiveProfile), "{error}");
    assert!(error.to_string().contains("bound to a program"), "{error}");
}
