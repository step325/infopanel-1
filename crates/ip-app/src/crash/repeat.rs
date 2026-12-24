//! A thread that raises the same panic over and over never comes back: in the MSVC
//! build, a panic in a `Drop` while another unwinds runs the `Drop` again for ever
//! (observed under Wine, to be seen on Windows) where elsewhere the process is ended.

use std::cell::Cell;
use std::time::{Duration, Instant};

/// The same panic this many times in a row, within [`WITHIN`], ends the process.
pub(super) const REPEATS: u32 = 20;
const WITHIN: Duration = Duration::from_secs(2);
/// How many of them are still reported.
const TOLD: u32 = 1;
/// For the last line to reach the log.
pub(super) const LAST_WORDS: Duration = Duration::from_millis(500);

/// What a panic is, after those before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Repeat {
    New,
    /// The one of just before, already reported.
    Again,
    /// Too many times: the thread is going round.
    Stuck,
}

/// The panics of this thread since the latest that was different or was caught.
struct Run {
    message: String,
    since: Instant,
    times: u32,
}

thread_local! {
    static RUN: Cell<Option<Run>> = const { Cell::new(None) };
}

/// Counts a panic of this thread, told by its message and place.
pub(super) fn seen(message: &str) -> Repeat {
    let now = Instant::now();
    let same = |run: &Run| run.message == message && now.duration_since(run.since) < WITHIN;
    let mut run = RUN.take().filter(same).unwrap_or_else(|| Run {
        message: message.to_owned(),
        since: now,
        times: 0,
    });
    run.times += 1;
    let found = match run.times {
        times if times >= REPEATS => Repeat::Stuck,
        times if times > TOLD => Repeat::Again,
        _ => Repeat::New,
    };
    RUN.set(Some(run));
    found
}

/// Whoever caught the panic has it in hand.
pub(super) fn forget() {
    RUN.set(None);
}
