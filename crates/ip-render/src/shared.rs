//! One numbered frame per profile, shared by everything that shows it. The drawing thread
//! asks which profiles are [due](SharedFrames::due), draws each once,
//! [publishes](SharedFrames::publish) it and [waits](SharedFrames::wait_due); the
//! consumers subscribe at their own rate and read. Only bytes cross the threads. There is nothing of Skia here.

mod pacer;
mod subscription;
mod wait;

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ip_frame::Frame;
use ip_model::Guid;

use pacer::Pacer;
pub use subscription::Subscription;

/// A frame of a profile.
#[derive(Debug, Clone)]
pub struct NumberedFrame {
    /// Grows each time the pixels of the profile change.
    pub number: u64,
    /// The pixels, shared by all the consumers.
    pub frame: Arc<Frame>,
}

/// What is shared about one profile, while somebody consumes it.
#[derive(Default)]
struct Shared {
    latest: Option<NumberedFrame>,
    /// Frames per second of each consumer.
    rates: HashMap<u64, u32>,
    drawing: Pacer,
}

impl Shared {
    fn fastest(&self) -> u32 {
        self.rates.values().copied().max().unwrap_or(1)
    }
}

#[derive(Default)]
struct State {
    profiles: HashMap<Guid, Shared>,
    /// The last number given to a consumer or a frame.
    last: u64,
    /// The drawing thread has been asked to end.
    stopped: bool,
}

impl State {
    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }
}

/// The handle to the shared frames; clones share them.
#[derive(Clone, Default)]
pub struct SharedFrames {
    state: Arc<Mutex<State>>,
    published: Arc<Condvar>,
    /// Tells the drawing thread that what it waits for has changed.
    wake: Arc<Condvar>,
}

impl SharedFrames {
    /// No profile and no consumer.
    pub fn new() -> Self {
        Self::default()
    }

    /// A panic elsewhere leaves nothing half done here, so the lock is still good.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Asks for the frames of a profile, `frames_per_second` at most.
    pub fn subscribe(&self, profile: Guid, frames_per_second: u32) -> Subscription {
        let mut state = self.lock();
        let consumer = state.next();
        let shared = state.profiles.entry(profile).or_default();
        shared.rates.insert(consumer, frames_per_second);
        drop(state);
        self.wake.notify_all();
        Subscription::new(self.clone(), profile, consumer, frames_per_second)
    }

    /// For the drawing thread: the profiles to draw at `now`, a monotonic time, each
    /// paced by its fastest consumer. Their slot is taken.
    pub fn due(&self, now: Duration) -> Vec<Guid> {
        let mut state = self.lock();
        let due = state.profiles.iter_mut().filter_map(|(&profile, shared)| {
            let rate = shared.fastest();
            shared.drawing.hasten(now, rate);
            shared.drawing.is_due(now).then(|| {
                shared.drawing.take(now, rate);
                profile
            })
        });
        due.collect()
    }

    /// How long until a profile is due; `None` while nobody consumes. The drawing thread
    /// sleeps with [`wait_due`](SharedFrames::wait_due), which a new consumer wakes.
    pub fn next_due(&self, now: Duration) -> Option<Duration> {
        let state = self.lock();
        let waits = state.profiles.values().map(|shared| {
            let mut drawing = shared.drawing;
            drawing.hasten(now, shared.fastest());
            drawing.remaining(now)
        });
        waits.min()
    }

    /// Hands over the frame just drawn. It gets a new number only when its pixels differ
    /// from the last one; a profile nobody consumes keeps nothing.
    pub fn publish(&self, profile: Guid, frame: Frame) {
        let mut state = self.lock();
        let number = state.next();
        let Some(shared) = state.profiles.get_mut(&profile) else {
            return;
        };
        let same = shared.latest.as_ref().is_some_and(|latest| {
            let old = &latest.frame;
            (old.width(), old.height()) == (frame.width(), frame.height())
                && old.data() == frame.data()
        });
        if !same {
            let frame = Arc::new(frame);
            shared.latest = Some(NumberedFrame { number, frame });
            drop(state);
            self.published.notify_all();
        }
    }

    fn latest(&self, profile: Guid) -> Option<NumberedFrame> {
        self.lock().profiles.get(&profile)?.latest.clone()
    }

    fn wait_newer(&self, profile: Guid, than: u64, timeout: Duration) -> Option<NumberedFrame> {
        let older = |state: &mut State| {
            let latest = state.profiles.get(&profile).and_then(|s| s.latest.as_ref());
            latest.is_none_or(|latest| latest.number <= than)
        };
        let waited = self
            .published
            .wait_timeout_while(self.lock(), timeout, older);
        let (state, result) = waited.unwrap_or_else(PoisonError::into_inner);
        if result.timed_out() {
            return None;
        }
        state.profiles.get(&profile)?.latest.clone()
    }

    fn set_rate(&self, profile: Guid, consumer: u64, frames_per_second: u32) {
        if let Some(shared) = self.lock().profiles.get_mut(&profile) {
            shared.rates.insert(consumer, frames_per_second);
        }
        self.wake.notify_all();
    }

    fn unsubscribe(&self, profile: Guid, consumer: u64) {
        let mut state = self.lock();
        let Some(shared) = state.profiles.get_mut(&profile) else {
            return;
        };
        shared.rates.remove(&consumer);
        if shared.rates.is_empty() {
            state.profiles.remove(&profile);
        }
    }
}
