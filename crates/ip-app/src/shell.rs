//! The thread of the notification icon and of the events of the system
//! ([`SystemThread`]), and how what it hears reaches the program.

#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::mpsc::channel;
use std::time::Duration;

use ip_platform::{PlatformError, SystemEvent, SystemListener, SystemOptions, SystemThread};

use crate::mail::Mail;
use crate::session::Event;

/// How long the system thread waits for a suspend to be done: Windows gives about two
/// seconds, more than the panels are waited for.
pub(crate) const SUSPEND_WAIT: Duration = Duration::from_millis(1900);
/// How long it waits for the program to save and stop at the end of the session: after
/// five seconds Windows says that the program keeps the session from ending.
pub(crate) const SESSION_WAIT: Duration = Duration::from_millis(4500);

/// Where the program gets its system thread, so that the tests can put their own.
pub trait Shell: fmt::Debug + Send + Sync {
    /// Starts it; `listener` is told of what happens.
    fn start(&self, listener: SystemListener) -> Result<SystemThread, PlatformError>;

    /// The name of the program whose window is in front, without extension; `None` when
    /// it cannot be told.
    fn foreground_process(&self) -> Option<String> {
        None
    }
}

/// That of this computer, with the icon of InfoPanel. Only Windows has one for now.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemShell;

impl Shell for SystemShell {
    fn start(&self, listener: SystemListener) -> Result<SystemThread, PlatformError> {
        SystemThread::start(SystemOptions::default(), listener)
    }

    fn foreground_process(&self) -> Option<String> {
        ip_platform::foreground_process()
    }
}

/// Hands the events to the interface thread. Windows waits for this to return: for a
/// suspend and for the end of the session it returns when the program has done what is
/// asked, or once it has waited long enough.
pub(crate) fn listener(mail: Mail) -> SystemListener {
    Box::new(move |event| tell(&mail, event))
}

/// How long `event` keeps the system thread waiting for the program.
fn waited(event: &SystemEvent) -> Option<Duration> {
    match event {
        SystemEvent::Suspending => Some(SUSPEND_WAIT),
        SystemEvent::SessionEnding => Some(SESSION_WAIT),
        _ => None,
    }
}

fn tell(mail: &Mail, event: SystemEvent) {
    let limit = waited(&event);
    let (done, answer) = channel();
    let done = limit.map(|_| done);
    // Nobody listens only when the program ends.
    let sent = mail.send(Event::System { event, done });
    if let Some(limit) = limit.filter(|_| sent.is_ok()) {
        // A program that ends meanwhile drops the request, and the wait ends too.
        let _ = answer.recv_timeout(limit);
    }
}
