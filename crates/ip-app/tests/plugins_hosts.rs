//! Where the hosts of the plugins write, and what of theirs the program opens. The
//! nearest tests are those of `plugins_added.rs`, about what is run and installed.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::path::Path;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use ip_plugins::HostState;
use ip_ui::{Backend, Page};
use plugin_bench::{FakeSystem, alone, card, program, protect, running, said};
use windows_fake::{Window, frame, play, until};

fn failed(window: &Window, name: &str) -> String {
    match &card(window.state().state(), name).unwrap().state {
        HostState::Failed { reason } => reason.clone(),
        other => panic!("{name} is {other:?}"),
    }
}

fn shown(window: &mut Window, text: &str) {
    let started = std::time::Instant::now();
    while window.query_all_by_label_contains(text).count() == 0 {
        assert!(started.elapsed().as_secs() < 10, "not told: {text}");
        frame(window);
    }
}

fn refused(window: &mut Window, name: &str) {
    until(window, "refused", |state| {
        card(state, name).is_some_and(|card| matches!(card.state, HostState::Failed { .. }))
    });
}

/// The hosts of an elevated program write where only administrators read and write:
/// nothing that a program without rights leaves in the data folder is on their way.
#[test]
fn the_hosts_of_an_elevated_program_write_in_a_protected_folder() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    protect(&scratch, &mut wiring);
    let logs = scratch.path().join("data/InfoPanel/logs");
    fs::create_dir_all(&logs).unwrap();
    fs::write(scratch.path().join("elsewhere"), b"kept").unwrap();
    fs::hard_link(scratch.path().join("elsewhere"), logs.join("plugin.log")).unwrap();
    play(&wiring, |window, _| running(window, "InfoPanel.StopWatch"));
    let hosts = scratch.path().join("ProgramData/infopanel-rs/hosts");
    assert_eq!(system.host_data(), Some(hosts.clone()));
    assert!(hosts.is_dir(), "not made before the host");
    assert_eq!(system.made_private(), [hosts]);
}

#[test]
fn a_folder_of_the_hosts_that_others_can_write_keeps_them_from_starting() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let mut wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    protect(&scratch, &mut wiring);
    wiring.folders.host_data = scratch.path().join("ProgramData/infopanel-rs/LooseHosts");
    play(&wiring, |window, _| {
        refused(window, "InfoPanel.StopWatch");
        let why = failed(window, "InfoPanel.StopWatch");
        assert!(why.contains("LooseHosts can be written by others"), "{why}");
        window.state_mut().state_mut().go_to(Page::Plugins);
        shown(window, "can be written by others");
    });
    assert_eq!(said(&system.said, "InfoPanel.StopWatch"), [""; 0]);
}

/// Where the program is not elevated the hosts write in the data folder: a file left there
/// that is also somewhere else keeps every host from starting.
#[test]
fn a_file_with_another_name_where_the_hosts_write_keeps_them_from_starting() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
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

/// A plugin names its file of settings: the elevated program does not reach a server
/// or a device for it.
#[test]
fn a_file_of_a_plugin_on_a_server_or_a_device_is_not_opened() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &[]);
    play(&wiring, |window, _| {
        for file in [r"\\server\share\a.ini", r"\\.\PhysicalDrive0"] {
            window.state_mut().backend_mut().open_file(Path::new(file));
        }
        shown(window, "on a server or a device is not opened");
    });
}
