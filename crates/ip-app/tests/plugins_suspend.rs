//! The plugins while the system is suspended. The nearest tests are those of
//! `plugins.rs`, which is at the limit of lines.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::path::Path;
use std::time::Duration;

use common::Scratch;
use ip_ui::PluginRequest;
use plugin_bench::{FakeSystem, alone, archive, ask, card, program, running, said};
use windows_fake::{Window, play, until, wait};

/// The line of `plugins.bin` for a bundled plugin, as the original writes it.
fn line(name: &str) -> String {
    let dll = Path::new("plugins").join(name).join(format!("{name}.dll"));
    format!("{}\r\n", dll.display())
}

fn starts(system: &FakeSystem, folder: &str) -> usize {
    let asked = said(&system.said, folder).into_iter();
    asked.filter(|one| one == "InitializeAsync").count()
}

fn switch(window: &mut Window, scratch: &Scratch, name: &str, on: bool) {
    let card = card(window.state().state(), name).unwrap();
    let key = card.package.state_key.clone();
    ask(window, scratch, PluginRequest::Enable { key, on });
}

/// P08-36: what a global shortcut and the suspend of the system will call: a
/// button is pressed, the hosts leave and come back.
#[test]
fn a_shortcut_presses_a_button_and_a_suspend_stops_the_hosts_until_the_resume() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    let asked = || said(&system.said, "InfoPanel.StopWatch");
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        let backend = window.state_mut().backend_mut();
        backend.plugin_shortcut("StopWatch", "Start");
        until(window, "shortcut", |_| {
            asked().iter().any(|one| one == "InvokeActionAsync")
        });
        window.state_mut().backend_mut().suspend_plugins();
        until(window, "stopped", |state| {
            card(state, "InfoPanel.StopWatch").is_some_and(|card| card.modules.is_empty())
        });
        assert_eq!(asked().last().unwrap(), "ShutdownAsync");
        window.state_mut().backend_mut().resume_plugins();
        running(window, "InfoPanel.StopWatch");
    });
    assert_eq!(starts(&system, "InfoPanel.StopWatch"), 2);
}

/// While suspended no host is started, by a switch either; what was switched on or
/// installed meanwhile is started by the resume, what was switched off is not.
#[test]
fn what_is_switched_on_or_installed_during_a_suspend_starts_at_the_resume() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let names = ["InfoPanel.Extras", "InfoPanel.StopWatch"];
    let wiring = program(&scratch, &system, &names);
    let states = scratch.path().join("data/plugins.bin");
    fs::write(&states, line("InfoPanel.Extras")).unwrap();
    let zip = scratch.path().join("InfoPanel.Clock.zip");
    fs::write(&zip, archive("InfoPanel.Clock")).unwrap();
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        window.state_mut().backend_mut().suspend_plugins();
        switch(window, &scratch, "InfoPanel.Extras", true);
        switch(window, &scratch, "InfoPanel.StopWatch", false);
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        until(window, "not installed", |state| {
            card(state, "InfoPanel.Clock").is_some_and(|card| !card.busy)
        });
        wait(window, Duration::from_millis(500));
        assert_eq!(starts(&system, "InfoPanel.Extras"), 0, "switched on");
        assert_eq!(starts(&system, "InfoPanel.Clock"), 0, "installed");
        let saved = fs::read_to_string(&states).unwrap();
        assert_eq!(saved, line("InfoPanel.StopWatch"));
        window.state_mut().backend_mut().resume_plugins();
        running(window, "InfoPanel.Extras");
        running(window, "InfoPanel.Clock");
        wait(window, Duration::from_millis(500));
    });
    assert_eq!(starts(&system, "InfoPanel.Extras"), 1);
    assert_eq!(starts(&system, "InfoPanel.Clock"), 1);
    assert_eq!(starts(&system, "InfoPanel.StopWatch"), 1, "off");
}
