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
#[cfg(unix)]
use ip_sensors::libre::HelperCommand;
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

/// A helper played by `data/fake_libre.sh`, linked in a program folder of the test; its
/// log is returned.
#[cfg(unix)]
fn fake_helper(wiring: &mut ip_app::app::Wiring, scratch: &Scratch) -> std::path::PathBuf {
    use std::os::unix::fs::symlink;

    wiring.folders.program = scratch.path().join("program");
    let helper = HelperCommand::beside(&wiring.folders.program);
    let helper = helper.program();
    std::fs::create_dir_all(helper.parent().unwrap()).unwrap();
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // A link to a committed file: one just written may not be run yet.
    symlink(here.join("tests/data/fake_libre.sh"), helper).unwrap();
    let beside = |suffix: &str| {
        let mut name = helper.as_os_str().to_owned();
        name.push(suffix);
        std::path::PathBuf::from(name)
    };
    let lines = here.join("../ip-sensors/tests/data/libre_protocol.jsonl");
    symlink(lines, beside(".lines")).unwrap();
    beside(".log")
}

/// The lines of the log of the helper that hold `part`.
#[cfg(unix)]
fn count(log: &std::path::Path, part: &str) -> usize {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    text.lines().filter(|line| line.contains(part)).count()
}

/// 04-12, CFG-09: from the page to the helper. The drives are told to the one that runs;
/// the interval of the drives ends it and starts another.
#[cfg(unix)]
#[test]
fn a_setting_of_the_page_restarts_the_helper_and_the_drives_alone_do_not() {
    let scratch = Scratch::new();
    let mut wiring = wiring(&scratch);
    let log = fake_helper(&mut wiring, &scratch);
    play(&wiring, |window, _| {
        let runs = || count(&log, "run");
        let told = || count(&log, r#""t":"storage""#);
        until(window, "started", |_| count(&log, r#""t":"start""#) == 1);
        window.state_mut().state_mut().go_to(ip_ui::Page::Settings);
        window.run_steps(3);
        for times in 1..=2 {
            window.get_by_label("Storage Monitoring").click();
            until(window, "drives not told", |_| told() == times);
        }
        assert_eq!((runs(), count(&log, "exited")), (1, 0));
        window
            .get_by_label("Increase Storage Polling Interval")
            .click();
        until(window, "not started again", |_| {
            count(&log, r#""t":"start""#) == 2
        });
        // The old one had ended before.
        assert_eq!((runs(), count(&log, "exited")), (2, 1));
    });
    assert_eq!(count(&log, "exited"), 2, "ended with the program");
}
