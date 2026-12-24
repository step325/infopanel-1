//! The order of ends and starts, with helpers that are slow to end.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::{Asked, Helper, Supervised};
use crate::logging::Log;

const LIMIT: Duration = Duration::from_secs(10);

type Events = Arc<Mutex<Vec<String>>>;

struct Fake {
    interval: i32,
    events: Events,
}

fn said(events: &Events, what: String) {
    events.lock().unwrap().push(what);
}

impl Helper for Fake {
    fn set_storage(&self, on: bool) {
        said(&self.events, format!("disks {on}"));
    }

    fn end(self) -> Result<(), String> {
        thread::sleep(Duration::from_millis(100));
        said(&self.events, format!("ended {}", self.interval));
        Ok(())
    }
}

fn asked(enabled: bool, interval: i32) -> Asked {
    Asked {
        enabled,
        storage: true,
        interval,
        external: None,
        drivers: 0,
    }
}

fn supervised() -> (Supervised<Fake>, Events) {
    let events = Events::default();
    let fake = |interval, events: &Events| Fake {
        interval,
        events: events.clone(),
    };
    let told = events.clone();
    // The real one starts nothing while it is off.
    let start = move |wanted: Asked| {
        wanted.enabled.then(|| {
            said(&told, format!("started {}", wanted.interval));
            fake(wanted.interval, &told)
        })
    };
    let first = fake(5, &events);
    let helper = Supervised::new(Some(first), asked(true, 5), start, Log::silent());
    (helper, events)
}

/// Every click of the field of the interval asks for another helper: never two read the
/// same hardware, and the old one has taken its values away before the new one comes.
#[test]
fn a_helper_is_started_only_after_the_old_one_has_ended() {
    let (helper, events) = supervised();
    for interval in [10, 20, 30] {
        helper.ask(asked(true, interval)).unwrap();
    }
    assert!(helper.settle(LIMIT));
    let events = events.lock().unwrap().clone();
    let mut alive = 1;
    for event in &events {
        alive += i32::from(event.starts_with("started"));
        alive -= i32::from(event.starts_with("ended"));
        assert!(alive <= 1, "two at once: {events:?}");
    }
    assert_eq!(events.last().unwrap(), "started 30", "{events:?}");
    assert_eq!(helper.running().as_ref().unwrap().interval, 30);
}

#[test]
fn a_change_of_the_disks_alone_is_told_to_the_running_helper() {
    let (helper, events) = supervised();
    let mut wanted = asked(true, 5);
    wanted.storage = false;
    helper.ask(wanted).unwrap();
    assert!(helper.settle(LIMIT));
    assert_eq!(*events.lock().unwrap(), ["disks false"]);
}

#[test]
fn switched_off_it_is_ended_and_the_end_of_the_program_waits_for_that() {
    let (helper, events) = supervised();
    helper.ask(asked(false, 5)).unwrap();
    helper.stop();
    assert_eq!(*events.lock().unwrap(), ["ended 5"]);
}

/// Another address, the helper in place of it, or the driver that has just arrived: each
/// is another source, the old one ended first.
#[test]
fn another_address_or_an_arrived_driver_starts_the_source_again() {
    let (helper, events) = supervised();
    let mut external = asked(true, 5);
    external.external = Some("nas:8085".to_owned());
    helper.ask(external).unwrap();
    assert!(helper.settle(LIMIT));
    let mut again = asked(true, 5);
    again.drivers = 1;
    helper.ask(asked(true, 5)).unwrap();
    assert!(helper.settle(LIMIT));
    helper.ask(again).unwrap();
    assert!(helper.settle(LIMIT));
    let twice = ["ended 5", "started 5"].repeat(3);
    assert_eq!(*events.lock().unwrap(), twice);
}
