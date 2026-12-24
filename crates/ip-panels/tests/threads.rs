//! Panel threads and their bounded stop. Real time, with short limits: no oracle,
//! the C# waits without limit (`BackgroundTask.cs:54-58`).

use std::sync::mpsc;
use std::time::{Duration, Instant};

use ip_panels::{PanelSet, PanelThread};
use ip_transport::StopSignal;

const LIMIT: Duration = Duration::from_millis(100);
const LONG: Duration = Duration::from_secs(10);

/// A job that ends when asked to.
fn obedient(stop: &StopSignal) {
    let _ = stop.wait_timeout(LONG);
}

#[test]
fn a_thread_ends_when_asked_to() {
    let thread = PanelThread::spawn("obedient", obedient).unwrap();
    assert!(!thread.is_finished());
    thread.request_stop();
    assert!(thread.wait(LONG));
    assert!(thread.is_finished());
}

#[test]
fn waiting_for_a_stuck_thread_gives_up_at_the_limit() {
    let (release, held) = mpsc::channel::<()>();
    let thread = PanelThread::spawn("stuck", move |_| {
        let _ = held.recv();
    })
    .unwrap();
    let started = Instant::now();
    thread.request_stop();
    assert!(!thread.wait(LIMIT));
    assert!(started.elapsed() >= LIMIT && started.elapsed() < LONG);
    release.send(()).unwrap();
    assert!(thread.wait(LONG));
}

#[test]
fn a_set_starts_a_panel_again_only_once_the_old_thread_has_ended() {
    let mut panels = PanelSet::default();
    let (release, held) = mpsc::channel::<()>();
    assert!(
        panels
            .start("a", move |_| {
                let _ = held.recv();
            })
            .unwrap()
    );
    assert!(panels.is_running("a"));
    assert!(!panels.start("a", obedient).unwrap());
    assert!(!panels.stop("a", LIMIT), "it is stuck");
    assert!(!panels.is_running("a"));
    assert!(
        !panels.start("a", obedient).unwrap(),
        "still holds the panel"
    );
    release.send(()).unwrap();
    assert!(panels.stop("a", LONG));
    assert!(panels.start("a", obedient).unwrap());
    assert!(panels.stop("a", LONG));
    assert!(panels.stop("never started", LIMIT));
}

#[test]
fn stopping_everything_asks_all_first_and_shares_one_limit() {
    let mut panels = PanelSet::default();
    let mut held = Vec::new();
    for id in ["b", "c"] {
        let (release, stuck) = mpsc::channel::<()>();
        held.push(release);
        panels
            .start(id, move |_| {
                let _ = stuck.recv();
            })
            .unwrap();
    }
    panels.start("a", obedient).unwrap();
    let started = Instant::now();
    let mut left = panels.stop_all(LIMIT);
    left.sort();
    assert_eq!(left, ["b", "c"]);
    assert!(started.elapsed() < LIMIT * 20);
    assert_eq!(panels.ids().len(), 2);
    drop(held);
    assert!(panels.stop_all(LONG).is_empty());
    assert!(panels.ids().is_empty());
}
