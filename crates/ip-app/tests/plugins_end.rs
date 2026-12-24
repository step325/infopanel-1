//! The button a shortcut presses and the end of the program: the hosts leave and none
//! is started after. The nearest tests are those of `plugins.rs`, which is near the
//! limit of lines and, after the window is gone, cannot tell the end of the program
//! from that of its threads.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

use common::Scratch;
use ip_ui::{AppState, Backend, PluginRequest};
use plugin_bench::{FakeSystem, alone, archive, ask, card, program, running, said};
use windows_fake::{Window, play, until};

fn starts(system: &FakeSystem, folder: &str) -> usize {
    let asked = said(&system.said, folder).into_iter();
    asked.filter(|one| one == "InitializeAsync").count()
}

/// The program is told that the interface is closing, and stays there.
fn end(window: &mut Window, scratch: &Scratch) {
    let store = ip_store::Store::new(ip_store::DataDir::new(scratch.path().join("spare")));
    let state = AppState::new(store, Default::default(), Default::default());
    window.state_mut().backend_mut().closing(&state);
}

/// P08-36: what a global shortcut will call.
#[test]
fn a_shortcut_presses_a_button() {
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
    });
}

/// 01-12: the end of the program stops every host, and no switch, "Reload" or import
/// asked meanwhile starts one.
#[test]
fn the_end_of_the_program_stops_the_hosts_and_none_is_started_after() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let names = ["InfoPanel.Extras", "InfoPanel.StopWatch"];
    let wiring = program(&scratch, &system, &names);
    // With the separators of the system, as the original writes the line.
    let folder = Path::new("plugins").join("InfoPanel.Extras");
    let dll = folder.join("InfoPanel.Extras.dll");
    let off = format!("{}\r\n", dll.display());
    fs::write(scratch.path().join("data/plugins.bin"), off).unwrap();
    let zip = scratch.path().join("InfoPanel.Clock.zip");
    fs::write(&zip, archive("InfoPanel.Clock")).unwrap();
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        let key_of = |window: &Window, name: &str| {
            let card = card(window.state().state(), name).unwrap();
            card.package.state_key.clone()
        };
        let extras = key_of(window, "InfoPanel.Extras");
        let watch = key_of(window, "InfoPanel.StopWatch");
        end(window, &scratch);
        // Already gone when the program says it has closed.
        let asked = said(&system.said, "InfoPanel.StopWatch");
        assert_eq!(asked.last().unwrap(), "ShutdownAsync");
        let on = PluginRequest::Enable {
            key: extras,
            on: true,
        };
        ask(window, &scratch, on);
        ask(window, &scratch, PluginRequest::Reload { key: watch });
        ask(window, &scratch, PluginRequest::Import { zip: zip.clone() });
        let installed = scratch.path().join("data/plugins/InfoPanel.Clock");
        until(window, "not installed", |_| installed.is_dir());
        thread::sleep(Duration::from_millis(500));
    });
    assert_eq!(starts(&system, "InfoPanel.Extras"), 0, "switched on");
    assert_eq!(starts(&system, "InfoPanel.Clock"), 0, "installed");
    assert_eq!(starts(&system, "InfoPanel.StopWatch"), 1, "reloaded");
}
