//! Suspend, resume and the end of the session, as the thread of the system tells them
//! to a program with a panel running.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod fake_shell;
mod panel_bench;
mod windows_fake;

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::Scratch;
use egui_kittest::kittest::Queryable;
use fake_shell::FakeShell;
use ip_platform::SystemEvent;
use ip_ui::{AppState, Page, PanelFamily, PanelKey};
use panel_bench::{openings, turing_entry, with_turing};
use windows_fake::{alone, frame, play, to_the_end, until, wait};

/// UI-10, 05-24, 06-32, 07-05, 11-05: Windows is answered once the panels have ended;
/// they start again after the resume.
#[test]
fn a_suspend_stops_the_panels_before_windows_is_answered_and_a_resume_starts_them() {
    let _turn = alone();
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let shell = FakeShell::with_icon();
    let mut wiring = panel_bench::program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let list = &mut settings.devices.turing;
        list.push(turing_entry("panel-a", "COM3"));
    });
    wiring.shell = Arc::new(shell.clone());
    let key = PanelKey::new(PanelFamily::Turing, "panel-a", "COM3");
    let running = |state: &AppState| {
        let status = state.panels.status.get(&key);
        status.is_some_and(|status| status.running && status.frames_per_second > 0)
    };
    play(&wiring, |window, _| {
        until(window, "not running", running);
        shell.tell(window, SystemEvent::Suspending);
        let sent = port.sent().len();
        wait(window, Duration::from_millis(1500));
        assert_eq!(port.sent().len(), sent, "ended before the answer");
        assert_eq!(openings(&bench), 1, "nothing starts while suspended");
        shell.tell(window, SystemEvent::Resumed);
        until(window, "not running again", |_| openings(&bench) == 2);
        until(window, "not running again", running);
    });
}

fn settings_file(scratch: &Scratch) -> String {
    let path: &Path = &scratch.path().join("data/settings.xml");
    fs::read_to_string(path).unwrap()
}

/// UI-11, 05-25, 06-33, 07-06, 11-06: when Windows is answered the settings are on the
/// disk, the panels are stopped, and the program ends.
#[test]
fn the_end_of_the_session_saves_and_stops_before_windows_is_answered() {
    let _turn = alone();
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let shell = FakeShell::with_icon();
    let mut wiring = panel_bench::program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let list = &mut settings.devices.turing;
        list.push(turing_entry("panel-a", "COM3"));
    });
    wiring.shell = Arc::new(shell.clone());
    play(&wiring, |window, _| {
        until(window, "nothing sent", |_| !port.sent().is_empty());
        window.state_mut().state_mut().go_to(Page::Settings);
        window.run_steps(3);
        window.get_by_label("Show grid lines").click();
        frame(window);
        assert!(!settings_file(&scratch).contains("<ShowGridLines>false<"));
        shell.tell(window, SystemEvent::SessionEnding);
        let saved = settings_file(&scratch);
        assert!(saved.contains("<ShowGridLines>false<"), "{saved}");
        let sent = port.sent().len();
        assert!(window.state().backend().finished());
        to_the_end(window);
        assert_eq!(port.sent().len(), sent, "stopped before the answer");
    });
}

/// A window of the system to choose a file holds the interface: the panels are stopped
/// all the same, at a suspend and at the end of the session.
#[test]
fn the_panels_are_stopped_while_the_interface_does_not_run() {
    let _turn = alone();
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let shell = FakeShell::with_icon();
    let mut wiring = panel_bench::program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let list = &mut settings.devices.turing;
        list.push(turing_entry("panel-a", "COM3"));
    });
    wiring.shell = Arc::new(shell.clone());
    let silent = |event: SystemEvent| {
        shell.tell_unheeded(event);
        let sent = port.sent().len();
        thread::sleep(Duration::from_millis(1500));
        assert_eq!(port.sent().len(), sent, "ended before the answer");
    };
    play(&wiring, |window, _| {
        until(window, "nothing sent", |_| !port.sent().is_empty());
        silent(SystemEvent::Suspending);
        wait(window, Duration::from_millis(1500));
        assert_eq!(openings(&bench), 1, "nothing starts while suspended");
        shell.tell_unheeded(SystemEvent::Resumed);
        until(window, "not running again", |_| openings(&bench) == 2);
        let sent = port.sent().len();
        until(window, "nothing sent again", |_| port.sent().len() > sent);
        silent(SystemEvent::SessionEnding);
        to_the_end(window);
    });
}
