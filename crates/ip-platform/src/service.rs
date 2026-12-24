//! The system thread: the one thread with a message loop that owns the notification
//! icon, the hotkeys and the hidden window that hears of suspension, resume and the end
//! of the session. It is not the thread of the overlays nor that of the interface: a
//! suspension must be handled while either is busy drawing.
//!
//! What happens is told to a [`SystemListener`] on that thread. For
//! [`SystemEvent::Suspending`] and [`SystemEvent::SessionEnding`] Windows is kept
//! waiting until the listener returns, so it stops the panels, with a time limit of its
//! own, before returning. For the rest it should only hand the event over.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel, sync_channel};
use std::thread::{self, Builder, JoinHandle};
use std::time::Duration;

use crate::error::system;
use crate::{Hotkey, PlatformError};

mod messages;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

pub use messages::{
    Refused, SystemCommand, SystemEvent, SystemListener, SystemOptions, SystemReady, SystemWaker,
};

/// How long the thread is waited for when it starts and ends.
const WAIT: Duration = Duration::from_secs(5);

/// The handle of the system thread. Dropping it ends the thread.
pub struct SystemThread {
    commands: Sender<SystemCommand>,
    wake: SystemWaker,
    finished: Receiver<()>,
    icon: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl SystemThread {
    /// Starts the system thread of this system. Only Windows has one for now. It does not
    /// wait for the icon, which is shown when the shell takes it, as
    /// [`SystemEvent::IconShown`] tells; hotkeys asked
    /// meanwhile are registered when the shell has answered or given up.
    pub fn start(options: SystemOptions, listener: SystemListener) -> Result<Self, PlatformError> {
        #[cfg(windows)]
        {
            Self::spawn(move |commands, ready| windows::run(options, listener, commands, ready))
        }
        #[cfg(not(windows))]
        {
            drop((options, listener));
            Err(PlatformError::Unsupported(
                "the notification icon and the hotkeys",
            ))
        }
    }

    /// Starts a system thread running `body`, which answers through [`SystemReady`] and
    /// then carries out the commands, each time it is woken, until
    /// [`SystemCommand::Quit`].
    pub fn spawn<F>(body: F) -> Result<Self, PlatformError>
    where
        F: FnOnce(Receiver<SystemCommand>, SystemReady) + Send + 'static,
    {
        let (commands, inbox) = channel();
        // A rendezvous: `SystemReady::up` succeeds only if the answer is taken here.
        let (answer, started) = sync_channel(0);
        let (ending, finished) = channel::<()>();
        let icon: Arc<AtomicBool> = Arc::default();
        let flag = Arc::clone(&icon);
        let run = move || {
            body(inbox, SystemReady { answer, icon: flag });
            drop(ending);
        };
        let thread = Builder::new()
            .name("system events".to_owned())
            .spawn(run)
            .map_err(system("start the system thread"))?;
        let wake = started
            .recv_timeout(WAIT)
            .map_err(|_| PlatformError::Thread("did not start"))??;
        Ok(Self {
            commands,
            wake,
            finished,
            icon,
            thread: Some(thread),
        })
    }

    fn send(&self, command: SystemCommand) -> Result<(), PlatformError> {
        self.commands
            .send(command)
            .map_err(|_| PlatformError::Thread("is gone"))?;
        (self.wake)();
        Ok(())
    }

    /// Registers these hotkeys, those of [`crate::hotkey_plan`], in the place of the
    /// ones registered. [`SystemEvent::HotkeysRegistered`] tells how it went.
    pub fn set_hotkeys(&self, hotkeys: Vec<Hotkey>) -> Result<(), PlatformError> {
        self.send(SystemCommand::Hotkeys(hotkeys))
    }

    /// Shows a notification from the icon; without an icon nothing is shown.
    pub fn notify(&self, title: &str, text: &str) -> Result<(), PlatformError> {
        self.send(SystemCommand::Notify {
            title: title.to_owned(),
            text: text.to_owned(),
        })
    }

    /// Whether the icon is shown. Without it the window must not be hidden: nothing
    /// would bring it back. It is `false` right after the start, until the shell takes
    /// the icon. [`SystemEvent::IconShown`] tells of each change while the thread runs.
    pub fn has_icon(&self) -> bool {
        self.icon.load(Ordering::SeqCst)
    }

    /// Removes the icon and the hotkeys and waits for the thread, five seconds at most.
    pub fn shutdown(mut self) -> Result<(), PlatformError> {
        self.finish()
    }

    fn finish(&mut self) -> Result<(), PlatformError> {
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        // A thread that is gone already has nothing left to remove.
        drop(self.send(SystemCommand::Quit));
        // From the listener the thread cannot be waited for: it ends on its return.
        if thread.thread().id() == thread::current().id() {
            return Ok(());
        }
        if self.finished.recv_timeout(WAIT) == Err(RecvTimeoutError::Timeout) {
            return Err(PlatformError::Thread("did not end"));
        }
        thread.join().map_err(|_| PlatformError::Thread("crashed"))
    }
}

impl Drop for SystemThread {
    fn drop(&mut self) {
        // There is nobody to tell: shutdown() does.
        drop(self.finish());
    }
}
