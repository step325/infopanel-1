//! While hosts are launching: a stop waits for the real end, and only a few start at once.

#![allow(clippy::unwrap_used)]

mod host_common;

use std::thread;
use std::time::{Duration, Instant};

use host_common::{PATIENCE, Rig, containers, plugins, rig, rig_with, spec, timings};
use ip_plugins::fake::FakeHost;
use ip_plugins::{HostEvent, HostState};

const DELAY: Duration = Duration::from_millis(300);
const SHORT: Duration = Duration::from_millis(100);

/// A rig with one host that is still connecting to its pipe.
fn launching() -> Rig {
    let rig = rig();
    rig.launcher.delay_launches(DELAY);
    rig.manager.add(spec("p"), true).unwrap();
    thread::sleep(Duration::from_millis(50));
    rig
}

#[test]
fn a_host_stopped_while_launching_is_waited_for() {
    let rig = launching();
    rig.manager.set_enabled("p", false).unwrap();
    assert!(!rig.manager.stop_all(Duration::from_millis(50)));
    assert!(rig.manager.stop_all(PATIENCE));
    assert!(rig.next_host().was_killed());
}

#[test]
fn a_reload_while_launching_starts_the_new_host_after_the_old_one() {
    let start = Instant::now();
    let rig = launching();
    rig.manager.reload("p").unwrap();
    // It says it is starting at once, while the old launch is still waited for.
    rig.until_state(|state| *state == HostState::Off);
    let next = rig.events.recv_timeout(SHORT);
    assert!(
        matches!(&next, Ok(HostEvent::State { state, .. }) if *state == HostState::Starting),
        "after Off came {next:?}"
    );
    let old = rig.next_host();
    let _new = rig.next_host();
    assert!(start.elapsed() >= DELAY * 2);
    assert!(old.was_killed());
}

/// Six plugins turned on together, and the four hosts that are launched.
fn six(rig: &Rig) -> Vec<FakeHost> {
    for key in ["a", "b", "c", "d", "e", "f"] {
        rig.manager.add(spec(key), true).unwrap();
    }
    (0..4).map(|_| rig.next_host()).collect()
}

#[test]
fn only_a_few_hosts_start_at_the_same_time() {
    let rig = rig();
    let mut first = six(&rig);
    assert!(rig.no_host_within(SHORT));
    assert!(first[0].serve_initialize(plugins("x"), containers("x")));
    let _fifth = rig.next_host();
    assert!(rig.no_host_within(SHORT));
}

#[test]
fn a_stop_does_not_wait_for_a_place() {
    let rig = rig();
    let _starting: Vec<_> = ["a", "b", "c", "d"]
        .map(|key| {
            rig.manager.add(spec(key), true).unwrap();
            rig.next_host()
        })
        .into();
    rig.manager.add(spec("e"), true).unwrap();
    assert!(rig.no_host_within(SHORT));
    let ending = rig.manager.remove("e").unwrap();
    assert!(ending.wait(PATIENCE));
}

#[test]
fn a_slow_start_gives_up_its_place() {
    let mut short = timings();
    short.initialize = SHORT;
    let rig = rig_with(short);
    let _first = six(&rig);
    let _others = [rig.next_host(), rig.next_host()];
}
