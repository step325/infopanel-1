//! What the player and the thread that plays say to each other.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::{Size, VideoFrame};

/// The state under the lock.
#[derive(Debug)]
pub(crate) struct State {
    pub(crate) stopped: bool,
    pub(crate) paused: bool,
    pub(crate) size: Size,
    /// Changes with the size: processes and frames of an older one are thrown away.
    pub(crate) generation: u64,
    /// Generation of the latest frame.
    shown: Option<u64>,
    pub(crate) latest: Option<VideoFrame>,
    /// Why the video was given up.
    pub(crate) failed: Option<String>,
    /// Why the last attempts gave no picture, while it goes on trying.
    pub(crate) trouble: Option<String>,
}

impl State {
    fn over(&self, generation: u64) -> bool {
        self.stopped || self.generation != generation
    }
}

/// The lock and the signal that something in it changed.
#[derive(Debug)]
pub(crate) struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    pub(crate) fn new(size: Size, paused: bool) -> Self {
        let state = State {
            stopped: false,
            paused,
            size,
            generation: 0,
            shown: None,
            latest: None,
            failed: None,
            trouble: None,
        };
        Self {
            state: Mutex::new(state),
            changed: Condvar::new(),
        }
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the state and wakes whoever waits for it.
    pub(crate) fn change(&self, with: impl FnOnce(&mut State)) {
        with(&mut self.lock());
        self.changed.notify_all();
    }

    /// Waits for as long as `again` holds, at most `limit`.
    fn wait_while(&self, limit: Duration, again: impl Fn(&State) -> bool) -> MutexGuard<'_, State> {
        // `None` for a limit past what the clock can hold: then it never comes.
        let deadline = Instant::now().checked_add(limit);
        let mut state = self.lock();
        while again(&state) {
            let left = deadline.map_or(limit, |end| end.saturating_duration_since(Instant::now()));
            if left.is_zero() {
                break;
            }
            let woken = self.changed.wait_timeout(state, left);
            state = woken.unwrap_or_else(PoisonError::into_inner).0;
        }
        state
    }

    /// Size and generation to play, or `None` when there is nothing left to do.
    pub(crate) fn wanted(&self) -> Option<(Size, u64)> {
        let state = self.lock();
        (!state.stopped && state.failed.is_none()).then_some((state.size, state.generation))
    }

    /// Whether what was started for this generation is of no use any more.
    pub(crate) fn over(&self, generation: u64) -> bool {
        self.lock().over(generation)
    }

    /// Sleeps; `false` if a stop or a new size cut the sleep short.
    pub(crate) fn sleep(&self, time: Duration, generation: u64) -> bool {
        !self
            .wait_while(time, |s| !s.over(generation))
            .over(generation)
    }

    /// Waits out a pause, but not before the first frame of a generation is out: a
    /// paused video still shows a picture. Returns whether it waited.
    pub(crate) fn hold(&self, generation: u64) -> bool {
        let held = |s: &State| s.paused && s.shown == Some(generation) && !s.over(generation);
        if !held(&self.lock()) {
            return false;
        }
        while held(&self.wait_while(Duration::from_secs(60), held)) {}
        true
    }

    /// Makes a frame the latest one and returns the one before.
    pub(crate) fn publish(&self, frame: VideoFrame, generation: u64) -> Option<VideoFrame> {
        let mut old = None;
        self.change(|state| {
            if !state.over(generation) {
                state.shown = Some(generation);
                state.trouble = None;
                old = state.latest.replace(frame);
            }
        });
        old
    }

    /// The first frame after `sequence`, waiting at most `limit` for it.
    pub(crate) fn newer(&self, sequence: u64, limit: Duration) -> Option<VideoFrame> {
        let older = |s: &State| s.latest.as_ref().is_none_or(|f| f.sequence <= sequence);
        let state = self.wait_while(limit, |s| older(s) && !s.stopped && s.failed.is_none());
        state.latest.clone().filter(|f| f.sequence > sequence)
    }
}
