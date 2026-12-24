//! A window thread that takes the pictures of the profiles and lets a test play the
//! user.

#![allow(clippy::unwrap_used)]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use ip_model::Guid;
use ip_overlay::{Command, FrameSource, Listener, OverlayError, OverlayEvent, Overlays, Ready};

pub const LIMIT: Duration = Duration::from_secs(20);

type Opened = (Guid, Box<dyn FrameSource>);

/// What the script of a test sees of the windows.
pub struct Seen {
    opened: Receiver<Opened>,
    events: Sender<(Guid, OverlayEvent)>,
    last: std::cell::RefCell<Option<Opened>>,
    started: Instant,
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
        let mut last = self.last.borrow_mut();
        let source = &mut last.as_mut().unwrap().1;
        let asked = Instant::now();
        loop {
            if let Some(found) = source.poll(self.started.elapsed()) {
                return (found.frame.width(), found.frame.height());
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

    /// Something happens on the last window.
    pub fn tell(&self, event: OverlayEvent) {
        let id = self.last.borrow().as_ref().unwrap().0;
        self.events.send((id, event)).unwrap();
    }
}

/// Windows made up by `script`, which runs on a thread of its own.
pub fn fake_windows(
    script: impl FnOnce(Seen) + Send + 'static,
) -> impl FnOnce(Box<dyn Listener>) -> Result<Overlays, OverlayError> {
    move |mut listener| {
        let (open, opened) = channel();
        let (events, told) = channel::<(Guid, OverlayEvent)>();
        thread::spawn(move || {
            while let Ok((id, event)) = told.recv() {
                listener.event(id, &event);
            }
        });
        let seen = Seen {
            opened,
            events,
            last: Default::default(),
            started: Instant::now(),
        };
        thread::spawn(move || script(seen));
        Overlays::spawn(move |commands, ready| body(commands, ready, open))
    }
}

fn body(commands: Receiver<Command>, ready: Ready, open: Sender<Opened>) {
    let (wake, woken) = channel::<()>();
    ready.up(Box::new(move || {
        let _ = wake.send(());
    }));
    while woken.recv().is_ok() {
        for command in commands.try_iter() {
            match command {
                Command::Open(profile, source) => drop(open.send((profile.guid, source))),
                Command::Quit => return,
                _ => {}
            }
        }
    }
}
