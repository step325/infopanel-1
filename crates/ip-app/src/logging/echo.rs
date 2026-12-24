//! The console, written by a thread of its own: one that takes no text, as the window of
//! Windows while some of it is selected, stops that thread and nobody else.

use std::io::Write;
use std::sync::mpsc::{Sender, SyncSender, channel, sync_channel};
use std::thread::Builder;
use std::time::Duration;

/// Lines kept for a console that is behind; the ones after them are dropped from it.
const WAITING: usize = 1000;

enum Message {
    Line(String),
    Mark(Sender<()>),
}

/// The way to the thread of the console.
#[derive(Clone)]
pub(super) struct Echo(SyncSender<Message>);

impl Echo {
    /// Starts the thread; `None` if the system refuses, and there is then no echo.
    pub(super) fn to(mut console: impl Write + Send + 'static) -> Option<Self> {
        let (messages, waiting) = sync_channel(WAITING);
        let write = move || {
            for message in waiting {
                match message {
                    // A program without a console loses nothing.
                    Message::Line(line) => drop(console.write_all(line.as_bytes())),
                    Message::Mark(written) => drop(written.send(())),
                }
            }
        };
        let thread = Builder::new().name("console log".to_owned());
        thread.spawn(write).ok()?;
        Some(Self(messages))
    }

    /// Hands a line over without waiting.
    pub(super) fn line(&self, line: &str) {
        drop(self.0.try_send(Message::Line(line.to_owned())));
    }

    /// Waits for the lines handed over so far, `limit` at most.
    pub(super) fn settle(&self, limit: Duration) {
        let (mark, written) = channel();
        // Refused when the console is too far behind to be waited for.
        if self.0.try_send(Message::Mark(mark)).is_ok() {
            // Past the limit the lines are left to the thread.
            let _ = written.recv_timeout(limit);
        }
    }
}
