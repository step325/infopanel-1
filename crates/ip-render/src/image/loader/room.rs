//! What downloaded SVG files may take while the helper is behind: the bytes of those that
//! wait for it, and the threads of the web that measure one themselves. Without a bound
//! the threads of the web either hold as many files as a profile names, or all stand in
//! line for the helper and download nothing else. A file that finds neither is dropped,
//! and downloaded again once something is given back.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::job::Job;
use super::pool::THREADS;

/// The most bytes that wait in the SVG line: two files of the largest size.
const WAITING: usize = 2 * ip_svg::LARGEST;
/// The most threads of the web that wait for the helper.
const MEASURING: usize = THREADS / 2;

#[derive(Default)]
struct State {
    bytes: usize,
    measuring: usize,
    /// Given back since a download was last put off no longer.
    freed: usize,
    later: VecDeque<Job>,
}

/// What is held and who waits for it.
#[derive(Clone, Default)]
pub(super) struct Waiting(Arc<Mutex<State>>);

/// Bytes counted among those waiting, until dropped.
pub(super) struct Room {
    waiting: Waiting,
    bytes: usize,
}

/// The place of a thread of the web that measures, until dropped.
pub(super) struct Place(Waiting);

/// What becomes of a downloaded file.
pub(super) enum Turn {
    /// It waits in the SVG line.
    Wait(Room),
    /// The thread that has it measures it.
    Measure(Place),
    /// It is dropped, to be downloaded again.
    Later,
}

impl Waiting {
    fn lock(&self) -> MutexGuard<'_, State> {
        // Counts and a line stay right whoever panicked holding them.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The turn of a file of `bytes` bytes, which `again` would download anew.
    pub(super) fn turn(&self, bytes: usize, again: Job) -> Turn {
        let mut state = self.lock();
        let waiting = self.clone();
        if state.bytes.saturating_add(bytes) <= WAITING {
            state.bytes += bytes;
            Turn::Wait(Room { waiting, bytes })
        } else if state.measuring < MEASURING {
            state.measuring += 1;
            Turn::Measure(Place(waiting))
        } else {
            // Decided and kept under one lock: what is held is given back later.
            state.later.push_back(again);
            Turn::Later
        }
    }

    /// The downloads to start again: one for each thing given back, and one if nothing
    /// is held, or nothing would ever wake those that are left.
    pub(super) fn due(&self) -> Vec<Job> {
        let mut state = self.lock();
        let idle = state.bytes == 0 && state.measuring == 0;
        let freed = std::mem::take(&mut state.freed).max(usize::from(idle));
        let due = freed.min(state.later.len());
        state.later.drain(..due).collect()
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let mut state = self.waiting.lock();
        state.bytes -= self.bytes;
        state.freed += 1;
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.measuring -= 1;
        state.freed += 1;
    }
}
