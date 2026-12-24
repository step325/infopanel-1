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
use eframe::egui::OutputCommand;
use egui_kittest::kittest::Queryable;
use ip_app::app::run_window;
use ip_app::mailbox;
use ip_ui::Page;
use windows_fake::{demo, fake_windows, frame, play, until};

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

/// CFG-05: closed before the half second is over, the end writes the change.
#[test]
fn a_setting_changed_just_before_closing_is_saved_by_the_end() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let path = scratch.path().join("data/settings.xml");
    let grid_off = || {
        let text = fs::read_to_string(&path).unwrap();
        text.contains("<ShowGridLines>false<")
    };
    play(&wiring, |window, seen| {
        seen.opened();
        window.state_mut().state_mut().go_to(Page::Settings);
        window.run_steps(3);
        window.get_by_label("Show grid lines").click();
        window.step();
        assert!(!window.state().state().settings.editor.show_grid_lines);
        assert!(!grid_off(), "written before the delay: nothing is proven");
    });
    assert!(grid_off(), "{}", fs::read_to_string(&path).unwrap());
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

/// 11-25, 11-26: the log of the run, as the page shows and copies it, begins with the
/// program and not with its window.
#[test]
fn the_logs_page_holds_the_run_from_its_first_line() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::Logs);
        window.run_steps(3);
        window.get_by_label("Copy to Clipboard").click();
        window.step();
        let commands = &window.output().platform_output.commands;
        let copied = |command: &OutputCommand| match command {
            OutputCommand::CopyText(text) => text.contains("data in "),
            _ => false,
        };
        assert!(commands.iter().any(copied), "{commands:?}");
    });
}
