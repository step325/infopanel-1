//! A panic while a profile is drawn costs that frame, not the drawing of the others, and
//! is told. A profile that panics at every try, or often, is given up, its window staying
//! as it was, until something of what it shows changes.

use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use ip_model::{Guid, Profile};

use crate::crash::caught;
use crate::scenes::Scene;

/// Panics in a row of one profile before it is no longer drawn.
const IN_A_ROW: u32 = 3;
/// Panics of one profile within [`WITHIN`], good frames between them or not, before it
/// is no longer drawn.
const IN_ALL: usize = 10;
const WITHIN: Duration = Duration::from_secs(600);
/// The least time between two lines in the log about one profile.
const TOLD_EVERY: Duration = Duration::from_secs(60);

pub(super) trait SameDrawing {
    /// Whether what is drawn from `other` is what is drawn from this one.
    fn same_drawing(&self, other: &Self) -> bool;
}

impl SameDrawing for Scene {
    /// Where the window is does not change what is in it.
    fn same_drawing(&self, other: &Self) -> bool {
        let moved = Profile {
            target_window: self.profile.target_window.clone(),
            window_x: self.profile.window_x,
            window_y: self.profile.window_y,
            ..other.profile.clone()
        };
        // By their bits: a scale that is not a number is the one it was.
        let scale = |profile: &Profile| profile.font_scale.to_bits();
        let without_scale = |profile: &Profile| Profile {
            font_scale: 0.0,
            ..profile.clone()
        };
        Arc::ptr_eq(&self.items, &other.items)
            && scale(&self.profile) == scale(&moved)
            && without_scale(&self.profile) == without_scale(&moved)
    }
}

/// What a try to draw came to.
pub(super) struct Outcome {
    /// What `draw` changed is not to be trusted.
    pub(super) panicked: bool,
    /// A line for the log.
    pub(super) say: Option<String>,
}

/// The tries of one profile with what it shows now.
#[derive(Default)]
struct Tries {
    in_a_row: u32,
    /// When the latest panics were.
    recent: VecDeque<Duration>,
    given_up: bool,
}

impl Tries {
    /// Counts a panic; `true` if the profile is given up for it.
    fn failed(&mut self, now: Duration) -> bool {
        self.in_a_row += 1;
        self.recent.push_back(now);
        while self.recent.front().is_some_and(|&at| at + WITHIN <= now) {
            self.recent.pop_front();
        }
        self.given_up = self.in_a_row >= IN_A_ROW || self.recent.len() >= IN_ALL;
        self.given_up
    }
}

/// What was told of one profile, whatever it showed.
#[derive(Default)]
struct Told {
    panics: u64,
    /// How many of them the latest line counted.
    counted: u64,
    at: Option<Duration>,
    reported: bool,
    /// What the latest panic said.
    why: String,
}

impl Told {
    fn failed(&mut self, failure: &(dyn Any + Send), report: Option<String>) {
        self.panics += 1;
        let said = failure.downcast_ref::<&str>().copied();
        let said = said.or_else(|| failure.downcast_ref::<String>().map(String::as_str));
        self.why = said.unwrap_or("no message").to_owned();
        if let Some(report) = report {
            self.reported = true;
            self.why = format!("{}; {report}", self.why);
        }
    }

    /// The line that is due: the first panic at once, then at most one a minute; that
    /// the profile is `given_up` now is told at once too, as nothing may come later.
    fn line(&mut self, now: Duration, given_up: bool) -> Option<String> {
        let soon = self.at.is_some_and(|at| now < at + TOLD_EVERY);
        if !given_up && (soon || self.panics == self.counted) {
            return None;
        }
        let first = self.at.is_none();
        (self.at, self.counted) = (Some(now), self.panics);
        let why = &self.why;
        if first {
            let limits = format!("{IN_A_ROW} panics in a row or {IN_ALL} in 10 minutes");
            return Some(format!(
                "drawing failed, will be given up after {limits}: {why}"
            ));
        }
        let state = if given_up {
            "given up, its window stays as it is"
        } else {
            "still tried"
        };
        let panics = self.panics;
        Some(format!("drawing failed {panics} times, {state}: {why}"))
    }
}

struct Watched<T> {
    scene: Arc<T>,
    tries: Tries,
    told: Told,
}

/// The panics of each profile.
pub(super) struct Panics<T>(HashMap<Guid, Watched<T>>);

impl<T> Default for Panics<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<T: SameDrawing> Panics<T> {
    /// Draws a profile with `draw` from `scene`, unless that was given up. `now` is the
    /// time since any fixed moment.
    pub(super) fn guard(
        &mut self,
        profile: Guid,
        scene: &Arc<T>,
        now: Duration,
        draw: impl FnOnce(),
    ) -> Outcome {
        let watched = self.0.entry(profile).or_insert_with(|| Watched {
            scene: Arc::clone(scene),
            tries: Tries::default(),
            told: Told::default(),
        });
        if !Arc::ptr_eq(&watched.scene, scene) {
            if !watched.scene.same_drawing(scene) {
                watched.tries = Tries::default();
            }
            watched.scene = Arc::clone(scene);
        }
        let (mut panicked, mut given_up) = (false, false);
        if !watched.tries.given_up {
            let (drawn, report) = caught(!watched.told.reported, draw);
            match drawn {
                Ok(()) => watched.tries.in_a_row = 0,
                Err(failure) => {
                    panicked = true;
                    given_up = watched.tries.failed(now);
                    watched.told.failed(failure.as_ref(), report);
                }
            }
        }
        let say = watched.told.line(now, given_up);
        Outcome { panicked, say }
    }
}

#[cfg(test)]
mod tests;
