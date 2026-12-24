//! The shared folder of an elevated program that somebody else made. The nearest tests
//! are those of `plugins_hosts.rs`, about the folder of the hosts inside it.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use ip_plugins::HostState;
use ip_ui::PluginRequest;
use plugin_bench::{FakeSystem, alone, archive, ask, card, plugin_folder, program, protect};
use plugin_bench::{running, said};
use windows_fake::{Window, frame, play, until};

fn shown(window: &mut Window, text: &str) {
    let started = std::time::Instant::now();
    while window.query_all_by_label_contains(text).count() == 0 {
        assert!(started.elapsed().as_secs() < 10, "not told: {text}");
        frame(window);
    }
}

/// What was in it is set aside, the user is told which folder and that the added
/// plugins are to be added again; the bundled ones run.
#[test]
fn a_shared_folder_of_others_is_set_aside_before_anything_in_it_is_used() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    let external = protect(&scratch, &mut wiring);
    plugin_folder(&external.join("InfoPanel.Planted"), "InfoPanel.Planted");
    fs::write(external.parent().unwrap().join("FOREIGN"), "x").unwrap();
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        until(window, "no note", |state| !state.plugins.notes.is_empty());
        let notes = window.state().state().plugins.notes.join("\n");
        assert!(notes.contains("infopanel-rs.set-aside-1"), "{notes}");
        assert!(notes.contains("add each of them again"), "{notes}");
        // The settings of every plugin were in that folder too, and why it may happen.
        for part in [
            "settings of the plugins",
            "come with the program",
            "restored",
        ] {
            assert!(notes.contains(part), "{part}: {notes}");
        }
        shown(window, "infopanel-rs.set-aside-1");
        assert!(card(window.state().state(), "InfoPanel.Planted").is_none());
    });
    assert_eq!(said(&system.said, "InfoPanel.Planted"), [""; 0]);
}

/// No host starts, of a bundled plugin either, and nothing is installed there.
#[test]
fn a_shared_folder_that_cannot_be_set_aside_keeps_every_host_from_starting() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    let external = protect(&scratch, &mut wiring);
    plugin_folder(&external.join("InfoPanel.Planted"), "InfoPanel.Planted");
    fs::write(external.parent().unwrap().join("STUCK"), "x").unwrap();
    let zip = scratch.path().join("InfoPanel.Clock.zip");
    fs::write(&zip, archive("InfoPanel.Clock")).unwrap();
    play(&wiring, |window, _| {
        for name in ["InfoPanel.StopWatch", "InfoPanel.Planted"] {
            until(window, name, |state| {
                card(state, name).is_some_and(|card| {
                    matches!(&card.state, HostState::Failed { reason }
                        if reason.contains("delete or rename it"))
                })
            });
        }
        shown(window, "delete or rename it");
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        shown(window, "The plugin was not imported");
    });
    for name in ["InfoPanel.StopWatch", "InfoPanel.Planted"] {
        assert_eq!(said(&system.said, name), [""; 0]);
    }
    assert!(!external.join("InfoPanel.Clock").exists());
}
