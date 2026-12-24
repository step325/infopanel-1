//! The handle of the window thread, which the rest of the program holds.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use ip_model::{Guid, Profile};

use crate::{FrameSource, Listener, OverlayError};

/// How long the thread is waited for, as `DisplayWindowManager.CloseAll` does.
const WAIT: Duration = Duration::from_secs(5);

/// Tells the window thread that commands are waiting for it.
pub type Waker = Box<dyn Fn() + Send + Sync>;

/// What is asked of the window thread.
pub enum Command {
    /// Open the window of a profile, or give it a new source.
    Open(Box<Profile>, Box<dyn FrameSource>),
    /// The profile has changed.
    Update(Box<Profile>),
    /// Close the window of a profile.
    Close(Guid),
    /// Answer on this channel: the thread is taking its commands.
    Ping(Sender<()>),
    /// Close all windows and end the thread.
    Quit,
}

/// How a window thread says whether it has started.
pub struct Ready(SyncSender<Result<Waker, OverlayError>>);

impl Ready {
    /// The thread takes commands, and `waker` calls its attention to them. `false` when
    /// nobody waits any more: no command will ever come, so the thread is to end.
    pub fn up(self, waker: Waker) -> bool {
        self.0.send(Ok(waker)).is_ok()
    }

    /// The thread cannot run.
    pub fn failed(self, why: OverlayError) {
        let _ = self.0.send(Err(why));
    }
}

/// The overlay windows of the program: one thread owns them all. Dropping it closes them.
///
/// Do not drop it nor call [`Overlays::shutdown`] from a [`Listener`], which runs on
/// that thread.
pub struct Overlays {
    commands: Sender<Command>,
    wake: Waker,
    finished: Receiver<()>,
    thread: Option<JoinHandle<()>>,
}

impl Overlays {
    /// Starts the window thread of this system. Only Windows has one for now.
    pub fn start(listener: Box<dyn Listener>) -> Result<Self, OverlayError> {
        #[cfg(windows)]
        {
            Self::spawn(move |commands, ready| crate::windows::run(listener, commands, ready))
        }
        #[cfg(not(windows))]
        {
            drop(listener);
            Err(OverlayError::Unsupported)
        }
    }

    /// Starts a window thread running `body`, which answers through [`Ready`] and then
    /// applies the commands, each time it is woken, until [`Command::Quit`].
    pub fn spawn<F>(body: F) -> Result<Self, OverlayError>
    where
        F: FnOnce(Receiver<Command>, Ready) + Send + 'static,
    {
        let (commands, inbox) = channel();
        // A rendezvous: `Ready::up` succeeds only if the answer is taken here.
        let (ready, started) = sync_channel(0);
        let (ending, finished) = channel::<()>();
        let run = move || {
            body(inbox, Ready(ready));
            drop(ending);
        };
        let thread = Builder::new()
            .name("overlay windows".to_owned())
            .spawn(run)
            .map_err(|source| OverlayError::System {
                action: "start the window thread",
                source,
            })?;
        let wake = started
            .recv_timeout(WAIT)
            .map_err(|_| OverlayError::Thread("did not start"))??;
        Ok(Self {
            commands,
            wake,
            finished,
            thread: Some(thread),
        })
    }

    fn send(&self, command: Command) -> Result<(), OverlayError> {
        self.commands
            .send(command)
            .map_err(|_| OverlayError::Thread("is gone"))?;
        (self.wake)();
        Ok(())
    }

    /// Opens the window of `profile`, which takes its pictures from `source`. It does
    /// not take the focus. What happens to it is told to the listener.
    pub fn open(&self, profile: Profile, source: Box<dyn FrameSource>) -> Result<(), OverlayError> {
        self.send(Command::Open(Box::new(profile), source))
    }

    /// Hands over the profile after a change: topmost, size and placement are applied.
    pub fn update(&self, profile: Profile) -> Result<(), OverlayError> {
        self.send(Command::Update(Box::new(profile)))
    }

    /// Closes the window of a profile, if it has one.
    pub fn close(&self, profile: Guid) -> Result<(), OverlayError> {
        self.send(Command::Close(profile))
    }

    /// Whether the window thread takes the commands: it is waited for `limit` at most.
    pub fn answers(&self, limit: Duration) -> bool {
        let (reply, answered) = channel();
        self.send(Command::Ping(reply)).is_ok() && answered.recv_timeout(limit).is_ok()
    }

    /// Closes all windows and waits for the thread, five seconds at most.
    pub fn shutdown(mut self) -> Result<(), OverlayError> {
        self.finish()
    }

    fn finish(&mut self) -> Result<(), OverlayError> {
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        // A thread that is gone already has nothing left to close.
        let _ = self.send(Command::Quit);
        if self.finished.recv_timeout(WAIT) == Err(RecvTimeoutError::Timeout) {
            return Err(OverlayError::Thread("did not end"));
        }
        thread.join().map_err(|_| OverlayError::Thread("crashed"))
    }
}

impl Drop for Overlays {
    fn drop(&mut self) {
        // There is nobody to tell: shutdown() does.
        let _ = self.finish();
    }
}
