use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::Latest;

const LIMIT: Duration = Duration::from_secs(10);

/// The task of the start with Windows: registering checks the whole program folder
/// first and is much slower than removing. Switched on and off again at once, nothing
/// is to stay registered.
#[test]
fn what_was_asked_last_is_done_last_and_never_two_at_once() {
    let done = Arc::new(Mutex::new(Vec::new()));
    let busy = Arc::new(Mutex::new(()));
    let (begun, started) = channel();
    let begun = Mutex::new(begun);
    let (told, one) = (done.clone(), busy.clone());
    let worker = Latest::new(move |enable: bool| {
        let _alone = one.try_lock().expect("two at once");
        let _ = begun.lock().unwrap().send(());
        thread::sleep(Duration::from_millis(if enable { 200 } else { 10 }));
        told.lock().unwrap().push(enable);
    });
    worker.ask(true).unwrap();
    started.recv_timeout(LIMIT).unwrap();
    for wanted in [false, true, false] {
        worker.ask(wanted).unwrap();
    }
    assert!(worker.settle(LIMIT));
    // What was asked in between is not done at all.
    assert_eq!(*done.lock().unwrap(), [true, false]);
}

#[test]
fn a_worker_with_nothing_left_takes_the_next_request() {
    let done = Arc::new(Mutex::new(Vec::new()));
    let told = done.clone();
    let worker = Latest::new(move |number: u8| told.lock().unwrap().push(number));
    assert!(worker.settle(Duration::ZERO), "idle from the start");
    for number in [1, 2] {
        worker.ask(number).unwrap();
        assert!(worker.settle(LIMIT));
    }
    assert_eq!(*done.lock().unwrap(), [1, 2]);
}

#[test]
fn waiting_for_a_worker_gives_up_at_the_limit() {
    let (release, held) = channel::<()>();
    let held = Mutex::new(held);
    let worker = Latest::new(move |()| {
        let _ = held.lock().unwrap().recv_timeout(LIMIT);
    });
    worker.ask(()).unwrap();
    assert!(!worker.settle(Duration::from_millis(20)));
    release.send(()).unwrap();
    assert!(worker.settle(LIMIT));
}
