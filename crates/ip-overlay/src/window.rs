//! What is kept of one window.

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;
use ip_model::Profile;
use ip_platform::{Monitor, Rect};

use crate::{FrameSource, Gesture, MAX_SIDE};

/// Whether the window is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Presence {
    /// Just made, not placed yet.
    New,
    Shown,
    /// Its monitor is not there.
    Hidden,
}

/// A drag of the window or of its border that has not ended.
pub(crate) struct Drag {
    pub gesture: Gesture,
    /// Where the window was when it began.
    pub start: Rect,
    /// The size the program knows of.
    pub told: (i32, i32),
    /// When the size last changed.
    pub changed: Duration,
    /// A new place or size of the profile, or other monitors, arrived meanwhile: the
    /// window is placed at the end.
    pub deferred: bool,
    /// The monitors were rearranged and the pointer has not moved the window since.
    pub rearranged: bool,
    /// The monitors there were when it began, then each list that came during it.
    pub seen: Layout,
}

impl Drag {
    pub fn new(gesture: Gesture, start: Rect, now: Duration, seen: Layout) -> Self {
        Self {
            gesture,
            start,
            told: (start.width, start.height),
            changed: now,
            deferred: false,
            rearranged: false,
            seen,
        }
    }
}

pub(crate) struct Window {
    pub profile: Profile,
    pub source: Box<dyn FrameSource>,
    pub rect: Rect,
    pub presence: Presence,
    /// The newest picture, kept for when the window moves, grows or comes back.
    pub picture: Option<Arc<Frame>>,
    /// The number of the picture on screen, so that it is not drawn twice.
    pub drawn: Option<u64>,
    pub drag: Option<Drag>,
    /// A failure has been told and nothing has succeeded since.
    pub failed: bool,
}

/// What of a list of monitors decides where windows go: names and bounds.
pub(crate) type Layout = Vec<(String, Rect)>;

/// The [`Layout`] of a list, the same however the system orders it.
pub(crate) fn layout(monitors: &[Monitor]) -> Layout {
    let named = |monitor: &Monitor| (monitor.device_name.clone(), monitor.bounds);
    let mut all: Layout = monitors.iter().map(named).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// A width or height a window can have.
pub(crate) fn side(of: i32) -> i32 {
    of.clamp(1, MAX_SIDE)
}

impl Window {
    pub fn new(profile: Profile, source: Box<dyn FrameSource>) -> Self {
        let rect = Rect {
            x: profile.window_x,
            y: profile.window_y,
            width: side(profile.width),
            height: side(profile.height),
        };
        Self {
            profile,
            source,
            rect,
            presence: Presence::New,
            picture: None,
            drawn: None,
            drag: None,
            failed: false,
        }
    }
}

/// Whether `new` asks for another place than `old` (`DisplayWindow.xaml.cs:622-623`).
pub(crate) fn placed_anew(old: &Profile, new: &Profile) -> bool {
    old.target_window != new.target_window
        || old.window_x != new.window_x
        || old.window_y != new.window_y
        || old.strict_window_matching != new.strict_window_matching
}
