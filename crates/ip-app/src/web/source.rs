//! What the web server shows: the list the program hands over and the frames the drawing
//! shares. A profile asked for is subscribed to, so that it is drawn, until nobody has
//! asked for it for a while.

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ip_frame::Frame;
use ip_model::Guid;
use ip_render::{SharedFrames, Subscription};
use ip_web::{PanelSource, ProfileSummary};

use crate::fps::Rate;
use crate::logging::Log;
use crate::mail::Mail;

const SOURCE: &str = "web";
/// How long a request waits for the first picture of a profile nobody was drawing.
const FIRST_PICTURE: Duration = Duration::from_secs(2);
/// How often a waiting request looks whether the server is stopping.
const STEP: Duration = Duration::from_millis(50);
/// A profile not asked for this long is not drawn for the web any more: longer than the
/// slowest refresh of the settings, one second.
pub(super) const IDLE_AFTER: Duration = Duration::from_secs(5);

struct Watched {
    subscription: Arc<Subscription>,
    /// Frames per second of the subscription.
    rate: u32,
    asked: Instant,
}

#[derive(Default)]
struct State {
    list: Vec<(Guid, ProfileSummary)>,
    watched: HashMap<Guid, Watched>,
}

pub(super) struct Source {
    state: Mutex<State>,
    /// `WebServerRefreshRate`, in milliseconds.
    refresh: AtomicI32,
    frames: SharedFrames,
    /// The frame rate of the settings, which the web does not exceed.
    rate: Rate,
    mail: Mail,
    log: Log,
    stopping: AtomicBool,
}

impl Source {
    pub(super) fn new(frames: SharedFrames, rate: Rate, mail: Mail, log: Log) -> Self {
        Self {
            state: Mutex::default(),
            refresh: AtomicI32::new(0),
            frames,
            rate,
            mail,
            log,
            stopping: AtomicBool::new(false),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn show(&self, list: Vec<(Guid, ProfileSummary)>) {
        self.state().list = list;
    }

    pub(super) fn set_refresh(&self, millis: i32) {
        self.refresh.store(millis, Ordering::Relaxed);
    }

    pub(super) fn stopping(&self, stopping: bool) {
        self.stopping.store(stopping, Ordering::SeqCst);
        if stopping {
            self.state().watched.clear();
        }
    }

    /// The profiles asked for within [`IDLE_AFTER`] of `now`; the others are let go.
    pub(super) fn watched(&self, now: Instant) -> HashSet<Guid> {
        let mut state = self.state();
        let recent = |watched: &Watched| now.saturating_duration_since(watched.asked) < IDLE_AFTER;
        state.watched.retain(|_, watched| recent(watched));
        state.watched.keys().copied().collect()
    }

    /// As many frames as the pages ask for, and no more than the settings allow.
    fn frames_per_second(&self) -> u32 {
        let millis = u32::try_from(self.refresh.load(Ordering::Relaxed)).unwrap_or(0);
        (1000 / millis.max(1)).clamp(1, self.rate.get())
    }

    /// The subscription to the profile at `index`, made at its first request, when the
    /// program is woken to hand it to the drawing, and made anew when the settings ask
    /// for another rate.
    pub(super) fn watch(&self, index: usize) -> Option<Arc<Subscription>> {
        let frames_per_second = self.frames_per_second();
        let mut state = self.state();
        let guid = state.list.get(index)?.0;
        let new = !state.watched.contains_key(&guid);
        let watched = state.watched.entry(guid).or_insert_with(|| Watched {
            subscription: Arc::new(self.frames.subscribe(guid, frames_per_second)),
            rate: frames_per_second,
            asked: Instant::now(),
        });
        if watched.rate != frames_per_second {
            // The new one is there before the old one goes: the profile stays drawn.
            watched.subscription = Arc::new(self.frames.subscribe(guid, frames_per_second));
            watched.rate = frames_per_second;
        }
        watched.asked = Instant::now();
        let subscription = watched.subscription.clone();
        drop(state);
        if new {
            self.mail.wake();
        }
        Some(subscription)
    }
}

impl PanelSource for Source {
    fn profiles(&self) -> Vec<ProfileSummary> {
        let state = self.state();
        state.list.iter().map(|(_, shown)| shown.clone()).collect()
    }

    fn frame(&self, index: usize) -> Option<Arc<Frame>> {
        let subscription = self.watch(index)?;
        let until = Instant::now() + FIRST_PICTURE;
        while !self.stopping.load(Ordering::SeqCst) && Instant::now() < until {
            if let Some(found) = subscription.wait_newer(0, STEP) {
                return Some(found.frame);
            }
        }
        None
    }

    fn failed(&self, index: usize, error: &dyn Error) {
        let said = format!("the picture of profile {index} is not made: {error}");
        self.log.error(SOURCE, &said);
    }

    fn refresh_rate_ms(&self) -> i32 {
        self.refresh.load(Ordering::Relaxed)
    }
}
