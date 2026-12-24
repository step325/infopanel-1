//! The main window over the real program: what the user does on the pages reaches the
//! overlay windows and the data folder. The nearest tests are those of `run.rs`, where
//! only the windows and the console speak.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;
use std::thread;
use std::time::Duration;

use common::{DEMO, Scratch, add_profile, logged, wiring};
use egui_kittest::kittest::Queryable;
use ip_app::app::run_window;
use ip_app::mailbox;
use ip_model::{DisplayItem, DisplayItems, SensorItem};
use ip_ui::Page;
use windows_fake::{demo, fake_windows, frame, play, until, wait};

/// CFG-29: the page switches, edits and removes; the overlay windows follow.
#[test]
fn the_overlay_windows_follow_what_the_pages_do_to_the_profiles() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    add_profile(&scratch.path().join("data"), "Second", "");
    play(&wiring, |window, seen| {
        let (first, second) = (seen.opened().0, seen.opened().0);
        assert_eq!(first, DEMO);
        let id = demo(window);
        let state = window.state_mut().state_mut();
        state.set_profile_active(id, false).unwrap();
        frame(window);
        assert_eq!(seen.closed(), DEMO);
        let state = window.state_mut().state_mut();
        state.set_profile_active(id, true).unwrap();
        frame(window);
        assert_eq!(seen.opened().0, DEMO);
        // "Fill screen" or "Reset position": the open window is given the new place.
        let state = window.state_mut().state_mut();
        let known = state.known_profiles().find(|p| p.guid == id);
        let mut moved = known.unwrap().clone();
        moved.window_x = 321;
        state.apply_profile(moved);
        frame(window);
        assert_eq!(seen.updated().window_x, 321);
        let state = window.state_mut().state_mut();
        state.delete_profile(id).unwrap();
        frame(window);
        assert_eq!(seen.closed(), DEMO);
        assert_ne!(second, DEMO);
    });
    // Its files went to the trash at the end (CFG-24, 01-28).
    let data = scratch.path().join("data");
    assert!(!data.join(format!("profiles/{DEMO}.xml")).exists());
    assert!(!data.join(format!("assets/{DEMO}")).exists());
    assert!(data.join("trash").is_dir());
}

/// CFG-03, CFG-05, CFG-11: what the user changed is saved, not what was read at start.
#[test]
fn a_changed_setting_is_saved_half_a_second_later() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let path = scratch.path().join("data/settings.xml");
    play(&wiring, |window, seen| {
        seen.opened();
        let state = window.state_mut().state_mut();
        state.go_to(Page::Settings);
        window.run_steps(3);
        assert!(
            !fs::read_to_string(&path)
                .unwrap()
                .contains("<ShowGridLines>false<")
        );
        window.get_by_label("Show grid lines").click();
        frame(window);
        let started = std::time::Instant::now();
        until(window, "not saved", |_| {
            let text = fs::read_to_string(&path).unwrap();
            text.contains("<ShowGridLines>false<")
        });
        assert!(
            started.elapsed() >= Duration::from_millis(400),
            "not at once"
        );
    });
    let saved = fs::read_to_string(path).unwrap();
    assert!(saved.contains("<ShowGridLines>false<"), "{saved}");
    // A change that is not of the sensors does not start their helper again: it is
    // said to be missing once at the start, and once more at the end.
    let log = logged(&wiring.folders.logs);
    let missing = log.matches("the helper is not there").count();
    assert_eq!(missing, 2, "{log}");
}

/// CFG-53, 01-37: a picture no list names goes to the trash, the others stay.
#[test]
fn an_unused_picture_goes_to_the_trash_at_the_end() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let assets = scratch.path().join(format!("data/assets/{DEMO}"));
    let unused = assets.join("unused.png");
    fs::copy(assets.join("alpha.png"), &unused).unwrap();
    play(&wiring, |_, seen| {
        seen.opened();
    });
    assert!(!unused.exists());
    assert!(assets.join("alpha.png").exists());
    assert!(assets.join("g2.png").exists());
}

/// What the program cannot do yet is answered, so that no page waits for ever.
#[test]
fn a_search_and_the_plugins_are_answered_as_not_there_yet() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        window.get_by_label("Discover").click();
        wait(window, Duration::from_millis(500));
        let said = window.query_all_by_label_contains("not connected to the program yet");
        assert!(said.count() > 0);
    });
    let log = logged(&wiring.folders.logs);
    assert!(log.contains("ending"), "{log}");
}

/// A second start while the main window runs: it is told that the windows were shown.
#[test]
fn a_second_start_wakes_the_program() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let other = wiring.clone();
    play(&wiring, |window, seen| {
        seen.opened();
        let second = thread::spawn(move || {
            let never = fake_windows(|_| {});
            run_window(&other, mailbox(), never, windows_fake::headless).unwrap_err()
        });
        while !second.is_finished() {
            frame(window);
        }
        let said = second.join().unwrap().to_string();
        assert!(said.contains("have been shown"), "{said}");
        // The overlay window is brought forward.
        assert_eq!(seen.opened().0, DEMO);
    });
}

/// CFG-50, 01-40, 04-30: the sensors of an imported profile are found again by name.
#[test]
fn the_sensors_of_an_imported_profile_are_bound_to_those_of_this_computer() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let out = scratch.path().join("out");
    fs::create_dir_all(&out).unwrap();
    play(&wiring, |window, _| {
        until(window, "no readings", |state| {
            !state.sensors.hwinfo.is_empty()
        });
        let row = window.state().state().sensors.hwinfo[0].clone();
        let state = window.state_mut().state_mut();
        let elsewhere = state.create_profile("Arial").unwrap();
        let mut item = SensorItem::default();
        item.binding.sensor_name.clone_from(&row.name);
        (item.binding.id, item.binding.entry_id) = (100, 5);
        let list = DisplayItems {
            items: vec![DisplayItem::Sensor(item)],
            ..DisplayItems::default()
        };
        state.store.save_items(&elsewhere, &list).unwrap();
        let archive = state.export_profile(elsewhere, &out).unwrap();
        let imported = state.import_profile(&archive).unwrap();
        until(window, "not bound", |state| {
            let list = state.store.load_items(&imported).unwrap().value().unwrap();
            let DisplayItem::Sensor(found) = &list.items[0] else {
                return false;
            };
            let binding = &found.binding;
            (binding.id, binding.instance, binding.entry_id) == (row.id, row.instance, row.entry)
        });
    });
}
