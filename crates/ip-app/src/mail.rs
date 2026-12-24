//! How other threads reach the interface: an event is queued and the interface, which
//! sleeps while nothing happens, is woken.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};

use ip_ui::Waker;

use crate::session::Event;

/// Nobody listens any more: the program is ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the program is ending")]
pub struct Unheard;

/// The sending side; clones reach the same program.
#[derive(Clone)]
pub struct Mail {
    events: Sender<Event>,
    waker: Arc<OnceLock<Waker>>,
}

/// The receiving side, which the program holds while it can still answer.
pub struct Inbox {
    pub(crate) events: Receiver<Event>,
}

/// The two sides of the events of one program.
pub fn mailbox() -> (Mail, Inbox) {
    let (events, heard) = channel();
    let waker = Arc::default();
    (Mail { events, waker }, Inbox { events: heard })
}

impl Mail {
    /// Queues `event` and wakes the interface; an error once nobody listens any more.
    pub fn send(&self, event: Event) -> Result<(), Unheard> {
        let sent = self.events.send(event);
        self.wake();
        sent.map_err(|_| Unheard)
    }

    /// Asks the interface for one more round; nothing before it has a window.
    pub(crate) fn wake(&self) {
        if let Some(waker) = self.waker.get() {
            waker.wake();
        }
    }

    /// Takes the waker of the window that now exists.
    pub(crate) fn wakes_with(&self, waker: Waker) {
        // One program has one window: a second waker is not expected.
        let _ = self.waker.set(waker);
    }
}
