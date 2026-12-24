//! The sensor sources as the settings ask, seen from the pages: the question about the
//! driver and another LibreHardwareMonitor. The nearest tests are those of
//! `sources.rs`, which have no window, and `settings_system.rs` of `ip-ui`, where the
//! program is not there.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Bench, Scratch, logged, wiring};
use egui_kittest::kittest::Queryable;
use ip_model::{Settings, write_settings};
use ip_sensors::pawnio::Status;
use windows_fake::{Window, frame, play, wait};

const NO_HELPER: &str = "the helper is not there";

fn until(window: &mut Window, what: &str, mut found: impl FnMut(&Window) -> bool) {
    let started = Instant::now();
    while !found(window) {
        assert!(started.elapsed() < Duration::from_secs(20), "{what}");
        frame(window);
    }
}

fn asks_for_the_driver(window: &Window) -> bool {
    window.query_all_by_label_contains("PawniO").count() > 0
}

/// UI-09, 04-12: without the driver the start asks about its site; once it is there the
/// helper is started again.
#[test]
fn the_driver_is_asked_about_and_the_helper_starts_again_when_it_arrives() {
    let scratch = Scratch::new();
    let mut wiring = wiring(&scratch);
    let bench = Bench::default();
    *bench.driver.lock().unwrap() = Some(Status::NotInstalled);
    wiring.hardware = Arc::new(bench.clone());
    let logs = wiring.folders.logs.clone();
    play(&wiring, |window, _| {
        until(window, "question", asks_for_the_driver);
        until(window, "note", |window| {
            let note = &window.state().state().sensors.libre_note;
            note.as_ref().is_some_and(|note| note.contains(NO_HELPER))
        });
        assert_eq!(logged(&logs).matches(NO_HELPER).count(), 1);
        let recent = Status::from_display_version(Some("2.1.0.0"));
        *bench.driver.lock().unwrap() = Some(recent);
        until(window, "started again", |_| {
            logged(&logs).matches(NO_HELPER).count() == 2
        });
        wait(window, Duration::from_millis(700));
        assert_eq!(logged(&logs).matches(NO_HELPER).count(), 2);
    });
}

/// 04-13: another LibreHardwareMonitor is read in place of the helper; it has its own
/// driver, and why it gives nothing is shown.
#[test]
fn another_hardware_monitor_is_read_in_place_of_the_helper() {
    let scratch = Scratch::new();
    let mut wiring = wiring(&scratch);
    let bench = Bench::default();
    *bench.driver.lock().unwrap() = Some(Status::NotInstalled);
    wiring.hardware = Arc::new(bench);
    let mut settings = Settings::default();
    // Nothing listens on this port.
    settings.sensors.libre_hardware_monitor_external = Some("127.0.0.1:1".to_owned());
    let file = scratch.path().join("data/settings.xml");
    std::fs::write(file, write_settings(&settings)).unwrap();
    let logs = wiring.folders.logs.clone();
    play(&wiring, |window, _| {
        until(window, "note", |window| {
            window.state().state().sensors.libre_note.is_some()
        });
        assert!(!asks_for_the_driver(window));
    });
    assert!(!logged(&logs).contains(NO_HELPER));
}
