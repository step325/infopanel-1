//! Letting go of what is slow to close, away from the drawing thread: dropping a player
//! waits for its thread and its `ffmpeg` to end.
//!
//! One thread does it, for one renderer. Dropping the [`Reaper`] waits for it, at most
//! [`LIMIT`], so that no process is left behind.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::thread;
use std::time::Duration;

/// What waits for the thread; past that the caller waits too.
const QUEUE: usize = 32;
/// Longest wait for the thread at the end.
const LIMIT: Duration = Duration::from_secs(5);
/// How often what is not ready yet is looked at again.
const POLL: Duration = Duration::from_millis(10);

/// Something to drop on the thread of the reaper.
pub(super) trait Finish: Send + 'static {
    /// `false` while it cannot be dropped yet: it is asked again.
    fn ready(&mut self) -> bool {
        true
    }
}

struct Line<T> {
    queue: SyncSender<T>,
    /// Disconnected once the thread has dropped everything.
    done: Receiver<()>,
}

/// Drops what it is given.
pub(super) struct Reaper<T> {
    /// Started by the first thing given.
    line: Option<Line<T>>,
}

impl<T> Default for Reaper<T> {
    fn default() -> Self {
        Self { line: None }
    }
}

fn run<T: Finish>(queue: &Receiver<T>) {
    let mut waiting: Vec<T> = Vec::new();
    loop {
        let next = match waiting.is_empty() {
            true => queue.recv().map_err(RecvTimeoutError::from),
            false => queue.recv_timeout(POLL),
        };
        match next {
            Ok(item) => waiting.push(item),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        waiting.retain_mut(|item| !item.ready());
    }
    while !waiting.is_empty() {
        thread::sleep(POLL);
        waiting.retain_mut(|item| !item.ready());
    }
}

/// `None` when the thread cannot be started.
fn start<T: Finish>() -> Option<Line<T>> {
    let (queue, taken) = sync_channel(QUEUE);
    let (running, done): (Sender<()>, _) = channel();
    let thread = thread::Builder::new().name("video-close".into());
    let spawned = thread.spawn(move || {
        run(&taken);
        drop(running);
    });
    spawned.ok().map(|_| Line { queue, done })
}

impl<T: Finish> Reaper<T> {
    pub(super) fn take(&mut self, item: T) {
        if self.line.is_none() {
            self.line = start();
        }
        // Without a thread it is dropped here, which is slow but leaves nothing behind.
        if let Some(line) = &self.line {
            drop(line.queue.send(item));
        }
    }
}

impl<T> Drop for Reaper<T> {
    fn drop(&mut self) {
        let Some(Line { queue, done }) = self.line.take() else {
            return;
        };
        drop(queue);
        // Nothing is ever sent: it ends when the thread does, or when the time is up.
        let _ = done.recv_timeout(LIMIT);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{Finish, Reaper};

    /// Takes this long to close, and counts itself once closed.
    struct Slow(Arc<AtomicUsize>);

    impl Finish for Slow {}

    impl Drop for Slow {
        fn drop(&mut self) {
            thread::sleep(Duration::from_millis(100));
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn what_is_slow_to_close_does_not_hold_the_caller_and_is_closed_at_the_end() {
        let closed = Arc::new(AtomicUsize::new(0));
        let mut reaper = Reaper::default();
        let started = Instant::now();
        for _ in 0..8 {
            reaper.take(Slow(Arc::clone(&closed)));
        }
        let taken = started.elapsed();
        assert!(taken < Duration::from_millis(50), "{taken:?}");
        drop(reaper);
        assert_eq!(closed.load(Ordering::SeqCst), 8);
    }
}
