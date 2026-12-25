//! The thread of the notification icon and of the events of the system
//! ([`SystemThread`]), and how what it hears reaches the program.

#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use ip_platform::{PlatformError, SystemEvent, SystemListener, SystemOptions, SystemThread};

use crate::mail::Mail;
use crate::panels::{Brake, SUSPEND_LIMIT};
use crate::session::Event;

/// How long the system thread stays at the end of the session, for the panels to stop
/// and the program to save and stop: after five seconds Windows says that the program
/// keeps the session from ending.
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

/// Hands the events to the interface thread. Windows waits for this to return: the
/// panels are stopped from here, at a suspend and at the end of the session, since a
/// window of the system to choose a file may be holding the interface; the end of the
/// session is handed over first, so that the program saves while the panels stop, and
/// this returns when it has saved and stopped, or once it has waited long enough.
pub(crate) fn listener(mail: Mail, brake: Brake) -> SystemListener {
    Box::new(move |event| tell(&mail, &brake, event))
}

fn tell(mail: &Mail, brake: &Brake, event: SystemEvent) {
    let started = Instant::now();
    // Here alone, in the order the system tells them: the interface may hear them late.
    match event {
        SystemEvent::Suspending => brake.pull(SUSPEND_LIMIT),
        SystemEvent::SessionEnding => brake.end(),
        SystemEvent::Resumed => brake.release(),
        _ => {}
    }
    let waited = event == SystemEvent::SessionEnding;
    let (done, answer) = channel();
    let done = waited.then_some(done);
    // Nobody listens only when the program ends.
    let sent = mail.send(Event::System { event, done });
    if waited {
        brake.pull(SUSPEND_LIMIT);
        if sent.is_ok() {
            // A program that ends meanwhile drops the request, and the wait ends too.
            let _ = answer.recv_timeout(SESSION_WAIT.saturating_sub(started.elapsed()));
        }
    }
}
