//! Turning plugins off, reloading, removing and closing the program.

#![allow(clippy::unwrap_used)]

mod host_common;

use std::thread;
use std::time::Duration;

use host_common::{PATIENCE, rig, rig_with, spec, timings};
use ip_plugins::{HostEvent, HostState};

#[test]
fn a_host_that_closes_instead_of_answering_is_stopped_without_being_killed() {
    let rig = rig();
    let mut host = rig.start("p");
    rig.manager.set_enabled("p", false).unwrap();
    let call = host.request().unwrap();
    assert_eq!(call.method, "ShutdownAsync");
    host.exit();
    assert!(rig.manager.stop_all(PATIENCE));
    assert!(!host.was_killed());
    assert_eq!(rig.manager.state("p"), Some(HostState::Off));
    assert_eq!(rig.manager.disabled(), ["p"]);
}

#[test]
fn turning_off_unloads_the_plugins_at_once_and_nothing_follows() {
    let rig = rig();
    let mut host = rig.start("p");
    rig.manager.set_enabled("p", false).unwrap();
    assert!(rig.manager.plugins("p").is_empty());
    host.notify("OnPluginError", serde_json::json!(["p", "late"]));
    let seen = rig.until_state(|state| *state == HostState::Off);
    assert!(
        seen.iter()
            .any(|event| matches!(event, HostEvent::Unloaded { .. }))
    );
    host.exit();
    assert!(rig.manager.stop_all(PATIENCE));
    assert!(rig.events.try_iter().next().is_none());
}

#[test]
fn a_host_that_ignores_the_shutdown_is_killed() {
    let rig = rig();
    let host = rig.start("p");
    rig.manager.set_enabled("p", false).unwrap();
    assert!(host.wait_exit(PATIENCE));
    assert!(host.was_killed());
}

#[test]
fn a_plugin_that_was_off_is_not_launched_until_turned_on() {
    let rig = rig();
    rig.manager.add(spec("p"), false).unwrap();
    assert!(rig.no_host_within(Duration::from_millis(100)));
    assert_eq!(rig.manager.disabled(), ["p"]);
    rig.manager.set_enabled("p", true).unwrap();
    rig.serve("p");
    assert!(rig.manager.disabled().is_empty());
}

#[test]
fn reloading_waits_for_the_old_host_to_end() {
    let rig = rig();
    let mut old = rig.start("p");
    rig.manager.reload("p").unwrap();
    assert!(rig.no_host_within(Duration::from_millis(100)));
    old.exit();
    rig.serve("p");
}

#[test]
fn closing_stops_every_host_and_saves_none_as_off() {
    let rig = rig();
    let mut first = rig.start("a");
    let mut second = rig.start("b");
    let hosts = thread::spawn(move || {
        for host in [&mut first, &mut second] {
            assert_eq!(host.request().unwrap().method, "ShutdownAsync");
            host.exit();
        }
    });
    assert!(rig.manager.stop_all(PATIENCE));
    hosts.join().unwrap();
    assert!(rig.manager.disabled().is_empty());
}

#[test]
fn a_removed_plugin_is_forgotten() {
    let rig = rig();
    let mut host = rig.start("p");
    rig.manager.remove("p").unwrap();
    assert_eq!(rig.manager.state("p"), None);
    host.exit();
    assert!(rig.manager.disabled().is_empty());
    assert!(rig.manager.reload("p").is_err());
}

#[test]
fn a_host_that_answers_the_shutdown_and_stays_is_killed_at_once() {
    // InfoPanel.exe --plugin-host: Program.cs:80-84 waits for the app to close the pipe,
    // which the original does at once (PluginHostConnection.cs:205-217).
    let mut patient = timings();
    patient.exit = PATIENCE;
    let rig = rig_with(patient);
    let mut host = rig.start("p");
    rig.manager.set_enabled("p", false).unwrap();
    let call = host.request().unwrap();
    host.reply(&call, serde_json::Value::Null);
    assert!(rig.manager.stop_all(Duration::from_secs(1)));
    assert!(host.was_killed());
}
