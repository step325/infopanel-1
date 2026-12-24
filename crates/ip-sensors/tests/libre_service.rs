//! The supervised helper process, played by a shell script.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

#[path = "common/helper.rs"]
mod helper;

use std::sync::Arc;
use std::time::Instant;

use helper::{Fake, PATIENCE, lines, timings, wait_for};
use ip_sensors::libre::{HelperCommand, LibreService, LibreSettings, LibreState};
use ip_sensors::{BlockKey, SensorStore};

const START: &str =
    r#"{"t":"start","proto":1,"storage":true,"smart_cycles":15,"interval_ms":2000}"#;

#[test]
fn a_running_helper_feeds_the_store_and_is_stopped_politely() {
    let fake = Fake::start("normal", timings());
    wait_for(|| fake.sensors() == 3);

    let status = fake.service.status();
    let running = LibreState::Running {
        version: "0.9.7-pre742".into(),
        elevated: true,
    };
    assert_eq!(status.state, running);
    assert_eq!(fake.service.catalog().unwrap().sensors.len(), 3);

    let Fake {
        service,
        store,
        file,
    } = fake;
    service.stop(PATIENCE).unwrap();

    let ran = ["run normal", START, r#"{"t":"stop"}"#, "exited"];
    assert_eq!(lines(&file), ran);
    assert_eq!(store.snapshot().block(&BlockKey::Libre).count(), 0);
}

#[test]
fn the_disks_are_switched_without_restarting() {
    let fake = Fake::start("normal", timings());
    wait_for(|| fake.sensors() == 3);

    fake.service.set_storage(false);

    wait_for(|| fake.sensors() == 2);
    assert!(
        fake.log()
            .contains(&r#"{"t":"storage","on":false}"#.to_owned())
    );
    assert_eq!(fake.service.status().restarts, 0);
}

#[test]
fn a_crashing_helper_is_restarted_a_limited_number_of_times() {
    let fake = Fake::start("crash", timings());

    wait_for(|| fake.service.status().state == LibreState::Failed);

    let runs = fake.log().iter().filter(|l| *l == "run crash").count();
    let status = fake.service.status();
    assert_eq!((runs, status.restarts), (3, 2));
    assert!(status.last_error.unwrap().contains('3'), "exit code");
    assert!(status.log.contains(&"boom".to_owned()));
    assert_eq!(fake.sensors(), 0);
    assert!(fake.service.catalog().is_none());
}

#[test]
fn a_helper_that_never_says_hello_is_replaced() {
    let mut limits = timings();
    limits.hello = std::time::Duration::from_millis(200);
    limits.restart.max_restarts = 1;

    let fake = Fake::start("mute", limits);

    wait_for(|| fake.service.status().state == LibreState::Failed);
    assert_eq!(fake.log(), ["run mute", "run mute"]);
}

#[test]
fn a_helper_that_goes_silent_is_replaced() {
    let mut limits = timings();
    limits.silence = std::time::Duration::from_millis(300);

    let fake = Fake::start("hang", limits);

    wait_for(|| fake.service.status().state == LibreState::Failed);
    assert_eq!(fake.service.status().restarts, 2);
    assert_eq!(fake.sensors(), 0);
}

#[test]
fn a_helper_that_ignores_stop_is_killed() {
    let fake = Fake::start("hang", timings());
    wait_for(|| fake.sensors() == 3);
    let Fake { service, store, .. } = fake;
    let asked = Instant::now();

    service.stop(PATIENCE).unwrap();

    assert!(asked.elapsed() < PATIENCE / 2);
    assert_eq!(store.snapshot().block(&BlockKey::Libre).count(), 0);
}

#[test]
fn dropping_the_service_stops_the_helper() {
    let fake = Fake::start("normal", timings());
    wait_for(|| fake.sensors() == 3);
    let Fake {
        service,
        store,
        file,
    } = fake;

    drop(service);

    assert_eq!(lines(&file).last().unwrap(), "exited");
    assert_eq!(store.snapshot().block(&BlockKey::Libre).count(), 0);
}

#[test]
fn broken_output_does_not_hurt() {
    let fake = Fake::start("garbage", timings());

    wait_for(|| fake.service.status().last_error.is_some());

    assert_eq!(fake.sensors(), 3);
    assert_eq!(fake.service.status().restarts, 0);
}

#[test]
fn an_incompatible_helper_is_not_restarted() {
    let fake = Fake::start("wrongproto", timings());

    wait_for(|| fake.service.status().state == LibreState::Failed);

    assert_eq!(fake.service.status().restarts, 0);
    assert!(
        fake.service
            .status()
            .last_error
            .unwrap()
            .contains("protocol 2")
    );
}

#[test]
fn a_missing_helper_is_given_up_on() {
    let command = HelperCommand::new("/nonexistent/InfoPanel.Sensors.Libre.exe");
    let store = Arc::new(SensorStore::new());
    let service =
        LibreService::start_with(command, LibreSettings::default(), store, timings()).unwrap();

    wait_for(|| service.status().state == LibreState::Failed);

    assert!(service.status().last_error.is_some());
}
