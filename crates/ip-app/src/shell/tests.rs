//! What the system thread waits for. The nearest tests are those of `session/events.rs`,
//! where the windows speak and nothing waits for more than an answer.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use ip_platform::SystemEvent;

use super::{SESSION_WAIT, SUSPEND_WAIT, listener};
use crate::mail::{Inbox, mailbox};
use crate::session::Event;

/// Tells `event` to the listener on a thread of its own; the channel says when it has
/// returned.
fn told(event: SystemEvent) -> (Inbox, Receiver<()>) {
    let (mail, inbox) = mailbox();
    let (returned, at) = std::sync::mpsc::channel();
    thread::spawn(move || {
        listener(mail)(event);
        returned.send(()).unwrap();
    });
    (inbox, at)
}

fn heard(inbox: &Inbox) -> (SystemEvent, Option<std::sync::mpsc::Sender<()>>) {
    let found = inbox.events.recv_timeout(Duration::from_secs(5)).unwrap();
    let Event::System { event, done } = found else {
        panic!("{found:?}");
    };
    (event, done)
}

#[test]
fn a_suspend_and_the_end_of_the_session_wait_until_the_program_has_done() {
    for event in [SystemEvent::Suspending, SystemEvent::SessionEnding] {
        let (inbox, returned) = told(event.clone());
        let (heard, done) = heard(&inbox);
        assert_eq!(heard, event);
        assert!(returned.recv_timeout(Duration::from_millis(300)).is_err());
        done.unwrap().send(()).unwrap();
        returned.recv_timeout(Duration::from_millis(500)).unwrap();
    }
}

/// A program that does not answer does not keep Windows waiting for ever.
#[test]
fn a_program_that_does_not_answer_is_waited_for_no_longer_than_the_limit() {
    let started = Instant::now();
    let (inbox, returned) = told(SystemEvent::Suspending);
    let (_, done) = heard(&inbox);
    returned.recv_timeout(SUSPEND_WAIT * 2).unwrap();
    assert!(started.elapsed() >= SUSPEND_WAIT - Duration::from_millis(100));
    drop(done);
    assert!(SUSPEND_WAIT < Duration::from_secs(2), "what Windows gives");
    assert!(SESSION_WAIT < Duration::from_secs(5));
}

/// A program that has stopped listening is not waited for at all.
#[test]
fn a_program_that_is_ending_is_not_waited_for() {
    let (mail, inbox) = mailbox();
    drop(inbox);
    let started = Instant::now();
    listener(mail)(SystemEvent::SessionEnding);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn the_other_events_are_handed_over_and_nothing_waits() {
    let resumed = SystemEvent::Resumed;
    let (inbox, returned) = told(resumed.clone());
    returned.recv_timeout(Duration::from_millis(500)).unwrap();
    let (event, done) = heard(&inbox);
    assert_eq!(event, resumed);
    assert!(done.is_none());
}
