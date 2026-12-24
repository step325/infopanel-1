//! A host that falls: it is started again a limited number of times, and what the user does
//! goes to the new one.

#![allow(clippy::unwrap_used)]

mod host_common;

use std::time::Duration;

use host_common::{PATIENCE, rig, rig_with, spec, timings};
use ip_plugins::{HostEvent, HostState};

fn restarting(state: &HostState) -> bool {
    matches!(state, HostState::Restarting { .. })
}

#[test]
fn a_crash_unloads_the_plugins_and_starts_a_new_host() {
    let rig = rig();
    let mut first = rig.start("p");
    first.exit();
    let seen = rig.until_state(restarting);
    assert!(seen.iter().any(|event| matches!(
        event,
        HostEvent::Unloaded { key, plugin_ids } if key == "p" && *plugin_ids == ["p"]
    )));
    rig.serve("p");
}

#[test]
fn a_closed_pipe_with_a_living_process_kills_it() {
    let rig = rig();
    let mut first = rig.start("p");
    first.close_pipe();
    rig.until_state(restarting);
    assert!(first.wait_exit(PATIENCE));
    assert!(first.was_killed());
}

#[test]
fn a_process_that_ends_with_its_pipe_still_open_is_noticed() {
    let rig = rig();
    let mut first = rig.start("p");
    first.exit_leaving_the_pipe_open();
    rig.until_state(restarting);
}

#[test]
fn after_three_restarts_the_host_is_failed_but_not_disabled() {
    let rig = rig();
    let mut host = rig.start("p");
    for _ in 0..3 {
        host.exit();
        host = rig.serve("p");
    }
    host.exit();
    rig.until_state(|state| matches!(state, HostState::Failed { .. }));
    assert!(rig.no_host_within(Duration::from_millis(100)));
    assert!(rig.manager.disabled().is_empty());
}

#[test]
fn turning_on_a_failed_host_gives_it_new_chances() {
    let rig = rig();
    rig.launcher.fail_next(4);
    rig.manager.add(spec("p"), true).unwrap();
    rig.until_state(|state| matches!(state, HostState::Failed { .. }));
    rig.manager.set_enabled("p", true).unwrap();
    rig.serve("p");
}

#[test]
fn a_plugin_turned_off_during_the_wait_is_not_started_again() {
    let mut slow = timings();
    slow.restart.first_delay = Duration::from_millis(300);
    let rig = rig_with(slow);
    let mut host = rig.start("p");
    host.exit();
    rig.until_state(restarting);
    rig.manager.set_enabled("p", false).unwrap();
    assert!(rig.no_host_within(Duration::from_millis(600)));
    assert_eq!(rig.manager.state("p"), Some(HostState::Off));
    assert_eq!(rig.manager.disabled(), ["p"]);
}

#[test]
fn a_host_that_can_no_longer_be_written_to_is_replaced() {
    let rig = rig();
    let mut first = rig.start("p");
    first.stop_reading();
    assert!(rig.manager.invoke_action("p", "p", "Start").is_err());
    rig.until_state(restarting);
    assert!(first.wait_exit(PATIENCE));
    assert!(first.was_killed());
    rig.serve("p");
}
