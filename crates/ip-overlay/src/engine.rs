//! All the windows and what happens to them, apart from the system: the window thread
//! turns its messages into calls of this.

mod drag;
mod draw;
mod input;

use std::collections::BTreeMap;

use ip_model::{Guid, Profile};
use ip_platform::{Monitor, Placement, Rect, place};

use crate::window::{Presence, Window, placed_anew, side};
use crate::{Command, Desktop, FrameSource, Listener, OverlayEvent, Response};
pub use input::PointerInput;

/// The overlay windows of a [`Desktop`].
pub struct Engine<D> {
    desktop: D,
    listener: Box<dyn Listener>,
    windows: BTreeMap<Guid, Window>,
    /// As listed at the last opening or change of the monitors.
    monitors: Vec<Monitor>,
    mouse: Option<input::Mouse>,
}

impl<D: Desktop> Engine<D> {
    /// No window yet.
    pub fn new(desktop: D, listener: Box<dyn Listener>) -> Self {
        Self {
            desktop,
            listener,
            windows: BTreeMap::new(),
            monitors: Vec::new(),
            mouse: None,
        }
    }

    /// The system the windows are on.
    pub fn desktop(&mut self) -> &mut D {
        &mut self.desktop
    }

    /// Whether a profile has a window, shown or waiting for its monitor.
    pub fn is_open(&self, profile: Guid) -> bool {
        self.windows.contains_key(&profile)
    }

    /// Whether some window is on the screen, so that frames are to be asked for.
    pub fn needs_ticks(&self) -> bool {
        let shown = |window: &Window| window.presence == Presence::Shown;
        self.windows.values().any(shown)
    }

    /// Does what a command asks; `false` after [`Command::Quit`].
    pub fn apply(&mut self, command: Command) -> bool {
        match command {
            Command::Open(profile, source) => self.open(*profile, source),
            Command::Update(profile) => self.update(*profile),
            Command::Close(profile) => self.close(profile),
            Command::Quit => {
                self.close_all();
                return false;
            }
        }
        true
    }

    fn tell(&mut self, profile: Guid, event: OverlayEvent) -> Response {
        self.listener.event(profile, &event)
    }

    fn list_monitors(&mut self) {
        // A list that cannot be had leaves the windows where the last one put them.
        if let Ok(monitors) = self.desktop.monitors() {
            self.monitors = monitors;
        }
    }

    /// Opens the window of a profile; one that is open already takes the new source and
    /// comes above the others (`DisplayWindowManager.cs:59-90`), without the focus.
    pub fn open(&mut self, profile: Profile, source: Box<dyn FrameSource>) {
        let id = profile.guid;
        self.list_monitors();
        if let Some(window) = self.windows.get_mut(&id) {
            window.source = source;
            window.drawn = None;
            if window.presence == Presence::Shown {
                self.desktop.show(id);
            }
            self.update(profile);
            return;
        }
        if let Err(error) = self.desktop.create(id, profile.topmost) {
            self.tell(id, OverlayEvent::Failed(error.to_string()));
            return;
        }
        self.windows.insert(id, Window::new(profile, source));
        self.relocate(id);
    }

    /// Applies a changed profile to its window. While the user drags it, the pointer
    /// decides where it is and how large.
    pub fn update(&mut self, profile: Profile) {
        let id = profile.guid;
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let topmost = (window.profile.topmost != profile.topmost).then_some(profile.topmost);
        let moved = placed_anew(&window.profile, &profile);
        window.profile = profile;
        if let Some(topmost) = topmost {
            self.desktop.set_topmost(id, topmost);
        }
        if window.drag.is_some() {
            return;
        }
        if moved {
            self.relocate(id);
            return;
        }
        let rect = Rect {
            width: side(window.profile.width),
            height: side(window.profile.height),
            ..window.rect
        };
        if rect != window.rect {
            self.settle(id, rect);
        }
    }

    /// Lists the monitors again and puts each window where its profile says, showing it
    /// again when its monitor is back.
    pub fn monitors_changed(&mut self) {
        self.list_monitors();
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            self.relocate(id);
        }
    }

    fn relocate(&mut self, id: Guid) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let before = window.presence;
        let Placement::At { x, y } = place(&self.monitors, &window.profile) else {
            if before != Presence::Hidden {
                window.presence = Presence::Hidden;
                if before == Presence::Shown {
                    self.desktop.hide(id);
                }
                self.tell(id, OverlayEvent::Hidden);
            }
            return;
        };
        let rect = Rect {
            x,
            y,
            width: side(window.profile.width),
            height: side(window.profile.height),
        };
        window.presence = Presence::Shown;
        self.settle(id, rect);
        if before != Presence::Shown {
            self.desktop.show(id);
            self.tell(id, OverlayEvent::Shown);
        }
    }

    /// Closes the window of a profile.
    pub fn close(&mut self, profile: Guid) {
        if self.windows.remove(&profile).is_none() {
            return;
        }
        self.drop_mouse(profile);
        self.desktop.destroy(profile);
    }

    fn close_all(&mut self) {
        let all: Vec<Guid> = self.windows.keys().copied().collect();
        for id in all {
            self.close(id);
        }
    }

    /// The user closed a window (Alt+F4).
    pub fn closed_by_user(&mut self, profile: Guid) {
        if self.is_open(profile) {
            self.close(profile);
            self.tell(profile, OverlayEvent::Closed);
        }
    }
}
