//! A window thread that takes the pictures of the profiles and lets a test play the
//! user.

#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::panic)]

mod headless;
mod places;
mod play;
mod thread_body;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ip_frame::Frame;
use ip_model::{Guid, Profile};
use ip_overlay::{FrameSource, Listener, OverlayError, OverlayEvent, Overlays, Response};

pub use headless::{Window, frame, headless, to_the_end, until, window};
pub use places::{moved_to, written};
pub use play::{demo, play, wait};
use thread_body::{Asked, body};

pub const LIMIT: Duration = Duration::from_secs(20);

/// The tests of a file take turns: under Wine `dwrite` faults when the programs of one
/// process make their fonts at the same moment (observed, as in `plugin_bench`).
pub fn alone() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

thread_local! {
    static END_DELAY: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// The window threads this thread starts from now on take `delay` to end. To be called
/// before [`fake_windows`] runs.
pub fn slow_to_end(delay: Duration) {
    END_DELAY.set(delay);
}

type Opened = (Guid, Box<dyn FrameSource>);
/// What happens on a window, and who wants to know the answer.
type Told = (Guid, OverlayEvent, Option<Sender<Response>>);

/// What the script of a test sees of the windows.
pub struct Seen {
    opened: Receiver<Opened>,
    closed: Receiver<Guid>,
    updated: Receiver<Profile>,
    events: Sender<Told>,
    last: std::cell::RefCell<Option<Opened>>,
    started: Instant,
    deaf: Arc<AtomicBool>,
}

impl Seen {
    /// Waits for a window to be opened and for its first picture.
    pub fn opened(&self) -> (String, u32, u32) {
        let (id, source) = self.opened.recv_timeout(LIMIT).unwrap();
        *self.last.borrow_mut() = Some((id, source));
        let (width, height) = self.frame();
        (id.to_string(), width, height)
    }

    /// The size of the next picture of the last window.
    fn frame(&self) -> (u32, u32) {
        let picture = self.picture();
        (picture.width(), picture.height())
    }

    /// The next picture of the last window.
    pub fn picture(&self) -> Arc<Frame> {
        let mut last = self.last.borrow_mut();
        let source = &mut last.as_mut().unwrap().1;
        let asked = Instant::now();
        loop {
            if let Some(found) = source.poll(self.started.elapsed()) {
                return found.frame;
            }
            assert!(asked.elapsed() < LIMIT, "no picture");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Asks the last window for its picture now, as a window thread keeps doing.
    pub fn take_frame(&self) {
        let mut last = self.last.borrow_mut();
        drop(last.as_mut().unwrap().1.poll(self.started.elapsed()));
        thread::sleep(Duration::from_millis(5));
    }

    /// Takes pictures until one of this size.
    pub fn wait_frame(&self, width: u32, height: u32) {
        let asked = Instant::now();
        while self.frame() != (width, height) {
            assert!(asked.elapsed() < LIMIT, "no picture of that size");
        }
    }

    /// No other window is opened within `wait`.
    pub fn nothing_else_opens(&self, wait: Duration) {
        let found = self.opened.recv_timeout(wait).map(|(id, _)| id);
        assert!(found.is_err(), "a window of {found:?}");
    }

    /// The window thread stops answering, as a stuck one.
    pub fn go_deaf(&self) {
        self.deaf.store(true, Ordering::SeqCst);
    }

    /// The window opened since the last look, if one was.
    pub fn newly_opened(&self) -> Option<String> {
        let (id, source) = self.opened.try_recv().ok()?;
        *self.last.borrow_mut() = Some((id, source));
        Some(id.to_string())
    }

    /// The window closed since the last look, if one was.
    pub fn newly_closed(&self) -> Option<String> {
        self.closed.try_recv().ok().map(|id| id.to_string())
    }

    /// Waits for a window to be closed.
    pub fn closed(&self) -> String {
        self.closed.recv_timeout(LIMIT).unwrap().to_string()
    }

    /// Waits for an open window to be given its profile again.
    pub fn updated(&self) -> Profile {
        self.updated.recv_timeout(LIMIT).unwrap()
    }

    /// Something happens on the last window.
    pub fn tell(&self, event: OverlayEvent) {
        self.send(event, None);
    }

    /// The same, giving what the program answered the window.
    pub fn ask(&self, event: OverlayEvent) -> Response {
        let (answer, answered) = channel();
        self.send(event, Some(answer));
        answered.recv_timeout(LIMIT).unwrap()
    }

    fn send(&self, event: OverlayEvent, answer: Option<Sender<Response>>) {
        let id = self.last.borrow().as_ref().unwrap().0;
        self.events.send((id, event, answer)).unwrap();
    }
}

/// Windows made up by `script`, which runs on a thread of its own.
pub fn fake_windows(
    script: impl FnOnce(Seen) + Send + 'static,
) -> impl FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError> {
    move |mut listener| {
        let (open, opened) = channel();
        let (close, closed) = channel();
        let (update, updated) = channel();
        let told_of = Asked {
            open,
            close,
            update,
        };
        let (events, told) = channel::<Told>();
        thread::spawn(move || {
            while let Ok((id, event, answer)) = told.recv() {
                let response = listener.event(id, &event);
                if let Some(answer) = answer {
                    let _ = answer.send(response);
                }
            }
        });
        let seen = Seen {
            opened,
            closed,
            updated,
            events,
            last: Default::default(),
            started: Instant::now(),
            deaf: Default::default(),
        };
        let deaf = seen.deaf.clone();
        thread::spawn(move || script(seen));
        let delay = END_DELAY.get();
        Overlays::spawn(move |commands, ready| {
            body(commands, ready, told_of, deaf);
            thread::sleep(delay);
        })
    }
}
