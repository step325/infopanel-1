//! All the windows and what happens to them, apart from the system: the window thread
//! turns its messages into calls of this.

mod drag;
mod draw;
mod input;
mod place;

use std::collections::BTreeMap;

use ip_model::{Guid, Profile};
use ip_platform::Monitor;

use crate::window::{Presence, Window};
use crate::{Command, Desktop, FrameSource, Listener, OverlayEvent, Response};
pub use input::PointerInput;

/// The overlay windows of a [`Desktop`].
pub struct Engine<D> {
    desktop: D,
    listener: Box<dyn Listener>,
    windows: BTreeMap<Guid, Window>,
    /// As last listed, by [`Engine::refresh_monitors`] alone: at an opening, a
    /// placement, a change of the monitors or the end of a drag.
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

    /// A request from outside to end the program, passed to the listener. No window is
    /// closed: the program does that in its own order.
    pub fn close_asked(&mut self) {
        self.listener.close_requested();
    }

    /// Does what a command asks; `false` after [`Command::Quit`].
    pub fn apply(&mut self, command: Command) -> bool {
        match command {
            Command::Open(profile, source) => self.open(*profile, source),
            Command::Update(profile) => self.update(*profile),
            Command::Close(profile) => self.close(profile),
            // Nobody listens any more when the wait was given up.
            Command::Ping(reply) => drop(reply.send(())),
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

    /// Opens the window of a profile; one that is open already takes the new source and
    /// comes above the others (`DisplayWindowManager.cs:59-90`), without the focus. One
    /// that was waiting for its monitor is shown if it is there now.
    pub fn open(&mut self, profile: Profile, source: Box<dyn FrameSource>) {
        let id = profile.guid;
        if let Some(window) = self.windows.get_mut(&id) {
            window.source = source;
            window.drawn = None;
            if window.presence == Presence::Shown {
                self.desktop.show(id);
            }
            let placing = self.take_profile(profile);
            self.refresh_monitors_for(id, placing.then_some(id));
            if placing {
                self.relocate(id);
            }
            return;
        }
        self.refresh_monitors_for(id, None);
        if let Err(error) = self.desktop.create(id, profile.topmost) {
            self.tell(id, OverlayEvent::Failed(error.to_string()));
            return;
        }
        self.windows.insert(id, Window::new(profile, source));
        self.relocate(id);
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
