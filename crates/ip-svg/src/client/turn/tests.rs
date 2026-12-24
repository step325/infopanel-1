#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Mutex;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use super::{Queue, take};

fn until(condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "never happened"
        );
        thread::sleep(Duration::from_millis(1));
    }
}

fn waiting(queue: &Queue) -> u64 {
    let state = queue.state.lock().unwrap();
    state.next - state.serving
}

#[test]
fn six_that_come_to_two_places_go_in_the_order_they_came() {
    static LINE: Queue = Queue::new();
    let mut held = vec![LINE.take(), LINE.take()];
    let order = Mutex::new(Vec::new());
    let gone = || order.lock().unwrap().len();
    thread::scope(|scope| {
        let mut leave = Vec::new();
        for i in 0..6 {
            let (sender, receiver) = channel::<()>();
            let order = &order;
            scope.spawn(move || {
                let _turn = LINE.take();
                order.lock().unwrap().push(i);
                let _ = receiver.recv();
            });
            leave.push(sender);
            until(|| waiting(&LINE) == i + 1);
        }
        for i in 0..2 {
            held.pop();
            until(|| gone() == i + 1);
        }
        for (i, sender) in leave.into_iter().enumerate() {
            until(|| gone() >= (i + 2).min(6));
            drop(sender);
        }
    });
    assert_eq!(*order.lock().unwrap(), [0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_turn_is_given_back_even_by_a_panic() {
    for _ in 0..3 {
        let lost = thread::spawn(|| {
            let _turn = take();
            panic!("lost while reading");
        });
        assert!(lost.join().is_err());
    }
    let _both = (take(), take());
}
