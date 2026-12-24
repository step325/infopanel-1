//! What the system thread waits for. The nearest tests are those of `session/events.rs`,
//! where the windows speak and nothing waits for more than an answer.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use ip_platform::SystemEvent;
use ip_render::SharedFrames;

use super::{SESSION_WAIT, listener};
use crate::logging::Log;
use crate::mail::{Inbox, Mail, mailbox};
use crate::panels::{Panels, SystemHardware};
use crate::session::Event;

/// The listener of a program with no panel.
fn heard_by(mail: Mail) -> ip_platform::SystemListener {
    let hardware = std::sync::Arc::new(SystemHardware);
    let panels = Panels::new(hardware, SharedFrames::new(), Log::silent(), mail.clone());
    listener(mail, panels.brake())
}

/// Tells `event` to the listener on a thread of its own; the channel says when it has
/// returned.
fn told(event: SystemEvent) -> (Inbox, Receiver<()>) {
    let (mail, inbox) = mailbox();
    let (returned, at) = std::sync::mpsc::channel();
    thread::spawn(move || {
        heard_by(mail)(event);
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
fn the_end_of_the_session_waits_until_the_program_has_done() {
    let (inbox, returned) = told(SystemEvent::SessionEnding);
    let (event, done) = heard(&inbox);
    assert_eq!(event, SystemEvent::SessionEnding);
    assert!(returned.recv_timeout(Duration::from_millis(300)).is_err());
    done.unwrap().send(()).unwrap();
    returned.recv_timeout(Duration::from_millis(500)).unwrap();
}

/// A program that does not answer does not keep Windows waiting for ever.
#[test]
fn a_program_that_does_not_answer_is_waited_for_no_longer_than_the_limit() {
    let started = Instant::now();
    let (inbox, returned) = told(SystemEvent::SessionEnding);
    let (_, done) = heard(&inbox);
    returned.recv_timeout(SESSION_WAIT * 2).unwrap();
    assert!(started.elapsed() >= SESSION_WAIT - Duration::from_millis(100));
    drop(done);
    assert!(SESSION_WAIT < Duration::from_secs(5), "what Windows gives");
}

/// A program that has stopped listening is not waited for at all.
#[test]
fn a_program_that_is_ending_is_not_waited_for() {
    let (mail, inbox) = mailbox();
    drop(inbox);
    let started = Instant::now();
    heard_by(mail)(SystemEvent::SessionEnding);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn the_other_events_are_handed_over_and_nothing_waits() {
    // A suspend too: what it asks is done on the thread of the system.
    for wanted in [SystemEvent::Resumed, SystemEvent::Suspending] {
        let (inbox, returned) = told(wanted.clone());
        returned.recv_timeout(Duration::from_millis(500)).unwrap();
        let (event, done) = heard(&inbox);
        assert_eq!(event, wanted);
        assert!(done.is_none());
    }
}
