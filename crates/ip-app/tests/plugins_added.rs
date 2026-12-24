//! The plugins the user adds: what is judged before their host, what is installed from
//! an archive or from the catalogue and what is removed. The nearest tests are those of
//! `plugins.rs`, which has bundled plugins only, and `install.rs` of `ip-plugins`,
//! without the program and its judge.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;

use common::{Scratch, logged};
use egui_kittest::kittest::Queryable;
use ip_plugins::{HostState, Origin};
use ip_ui::{Page, PluginRequest};
use plugin_bench::{
    CLOCK_REPO, FakeSystem, alone, archive, ask, card, plugin_folder, program, protect, running,
    said,
};
use windows_fake::{Window, play, until};

fn shows(window: &Window, text: &str) -> bool {
    window.query_all_by_label_contains(text).count() > 0
}

fn failed(window: &Window, name: &str) -> String {
    match &card(window.state().state(), name).unwrap().state {
        HostState::Failed { reason } => reason.clone(),
        other => panic!("{name} is {other:?}"),
    }
}

/// 03-71, P08-04, P08-52: a plugin somebody else can write is not run and the page says
/// why; those of the C# program are not taken along.
#[test]
fn an_added_plugin_that_others_can_write_is_not_loaded() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &[]);
    let external = protect(&scratch, &mut wiring);
    for name in ["InfoPanel.Good", "InfoPanel.Loose"] {
        plugin_folder(&external.join(name), name);
    }
    let original = scratch
        .path()
        .join("ProgramData/InfoPanel/plugins/InfoPanel.Old");
    plugin_folder(&original, "InfoPanel.Old");
    play(&wiring, |window, _| {
        running(window, "InfoPanel.Good");
        until(window, "notes", |state| state.plugins.notes.len() == 2);
        assert!(failed(window, "InfoPanel.Loose").contains("can be written by others"));
        let notes = window.state().state().plugins.notes.join("\n");
        assert!(notes.contains("can be written by others"), "{notes}");
        assert!(notes.contains("add each of them again"), "{notes}");
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        assert!(shows(window, "can be written by others"));
        assert!(card(window.state().state(), "InfoPanel.Old").is_none());
    });
    assert_eq!(said(&system.said, "InfoPanel.Loose"), [""; 0]);
    assert!(logged(&wiring.folders.logs).contains("InfoPanel.Loose.dll is not loaded"));
}

/// The hosts write in the data folder with the rights of the program: a file left there
/// that is also somewhere else keeps every host from starting.
#[test]
fn a_file_with_another_name_where_the_hosts_write_keeps_them_from_starting() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    protect(&scratch, &mut wiring);
    let logs = scratch.path().join("data/InfoPanel/logs");
    fs::create_dir_all(&logs).unwrap();
    let elsewhere = scratch.path().join("elsewhere");
    fs::write(&elsewhere, b"kept").unwrap();
    fs::hard_link(&elsewhere, logs.join("plugin.log")).unwrap();
    play(&wiring, |window, _| {
        until(window, "refused", |state| {
            card(state, "InfoPanel.StopWatch")
                .is_some_and(|card| matches!(card.state, HostState::Failed { .. }))
        });
        let why = failed(window, "InfoPanel.StopWatch");
        assert!(why.contains("another name elsewhere"), "{why}");
    });
    assert_eq!(said(&system.said, "InfoPanel.StopWatch"), [""; 0]);
    assert_eq!(fs::read(&elsewhere).unwrap(), b"kept");
}

/// Switches off the one added plugin and removes it, confirming.
fn remove(window: &mut Window, name: &str) {
    window.get_by_label("Enabled").click();
    // Also without its host: the line of its consumption, above the button, moves it
    // when it goes.
    until(window, "off", |state| {
        card(state, name).is_some_and(|card| !card.enabled && card.usage.is_none())
    });
    window.run_steps(2);
    window.get_by_label("Uninstall plugin").click();
    window.run_steps(2);
    let buttons = window.query_all_by_label("Uninstall").collect::<Vec<_>>();
    buttons.last().unwrap().click();
    drop(buttons);
    until(window, "removed", |state| card(state, name).is_none());
}

/// P08-45, P08-47, P08-49: a ZIP chosen is installed and started at once; the plugin is
/// removed with its folder. A broken archive is told and installs nothing.
#[test]
fn a_plugin_is_installed_from_a_zip_and_removed() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &[]);
    let zip = scratch.path().join("InfoPanel.Clock.zip");
    fs::write(&zip, archive("InfoPanel.Clock")).unwrap();
    let broken = scratch.path().join("InfoPanel.Broken.zip");
    fs::write(&broken, b"not a zip").unwrap();
    let folder = scratch.path().join("data/plugins/InfoPanel.Clock");
    play(&wiring, |window, _| {
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        running(window, "InfoPanel.Clock");
        let clock = card(window.state().state(), "InfoPanel.Clock").unwrap();
        assert_eq!(clock.package.origin, Origin::External);
        assert!(folder.join("InfoPanel.Clock.dll").is_file());
        ask(
            window,
            &scratch,
            PluginRequest::Import {
                zip: broken.clone(),
            },
        );
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        let started = std::time::Instant::now();
        while !shows(window, "The plugin was not imported") {
            assert!(started.elapsed().as_secs() < 10, "not told");
            windows_fake::frame(window);
        }
        remove(window, "InfoPanel.Clock");
        assert!(!folder.exists());
    });
    assert_eq!(
        said(&system.said, "InfoPanel.Clock"),
        ["InitializeAsync", "ShutdownAsync"]
    );
    assert!(
        !scratch
            .path()
            .join("data/plugins/InfoPanel.Broken")
            .exists()
    );
}

/// P08-50, P08-53, P08-54: the catalogue of `plugins.json`, the notes of a release and
/// its install.
#[test]
fn a_plugin_of_the_catalogue_is_installed_with_its_notes_shown() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    system.publish(archive("InfoPanel.Clock"));
    let wiring = program(&scratch, &system, &[]);
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        window.get_by_label("Discover").click();
        let click = |window: &mut Window, label: &str| {
            let started = std::time::Instant::now();
            while window.query_by_label(label).is_none() {
                assert!(started.elapsed().as_secs() < 10, "no {label}");
                windows_fake::frame(window);
            }
            window.get_by_label(label).click();
            window.run_steps(2);
        };
        click(window, "Show releases");
        click(window, "What's New");
        assert!(shows(window, "a new face"));
        click(window, "Install");
        running(window, "InfoPanel.Clock");
    });
    let hub = scratch.path().join("data/plugins/InfoPanel.Clock/.hub");
    assert_eq!(fs::read_to_string(hub).unwrap(), CLOCK_REPO);
}
