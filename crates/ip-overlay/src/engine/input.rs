//! The mouse and the keyboard of the windows, in the order of `Window_MouseDown`
//! (`DisplayWindow.xaml.cs:874-954`).

use std::time::Duration;

use ip_model::Guid;

use super::Engine;
use crate::{
    Button, Desktop, Gesture, Key, KeyEvent, Modifiers, OverlayEvent, Point, PointerAction,
    PointerEvent, Response, Zone, border_width, zone_at,
};

/// The mouse as the system gives it: on the desktop.
#[derive(Debug, Clone, Copy)]
pub struct PointerInput {
    /// What happened; never [`PointerAction::Lost`], see [`Engine::capture_lost`].
    pub action: PointerAction,
    /// Where on the virtual desktop, in physical pixels.
    pub screen: Point,
    /// The modifiers held.
    pub modifiers: Modifiers,
}

/// The buttons held, and the window that has the mouse.
#[derive(Debug, Clone, Copy)]
pub(super) struct Mouse {
    window: Guid,
    held: u8,
    /// Those whose press the program heard of: only theirs are the releases it hears.
    told: u8,
    last: PointerEvent,
}

/// Esc, by its Windows virtual code.
const ESCAPE: Key = Key::Other(0x1B);

fn bit(button: Button) -> u8 {
    match button {
        Button::Left => 1,
        Button::Middle => 2,
        Button::Right => 4,
    }
}

impl<D: Desktop> Engine<D> {
    /// The part of a window under a point of the desktop: always [`Zone::Inside`] when
    /// its profile cannot be resized.
    pub fn zone(&mut self, profile: Guid, at: Point) -> Zone {
        match self.windows.get(&profile) {
            Some(window) if window.profile.resize => {
                let rect = window.rect;
                zone_at(rect, at, border_width(self.desktop.dpi(profile)))
            }
            _ => Zone::Inside,
        }
    }

    /// The mouse on a window. `now` is on the clock of [`Engine::tick`].
    pub fn pointer(&mut self, profile: Guid, input: PointerInput, now: Duration) {
        let Some(window) = self.windows.get(&profile) else {
            return;
        };
        let event = PointerEvent {
            action: input.action,
            at: Point {
                x: input.screen.x.saturating_sub(window.rect.x),
                y: input.screen.y.saturating_sub(window.rect.y),
            },
            modifiers: input.modifiers,
        };
        let busy = window.drag.is_some();
        if let Some(mouse) = self.mouse.as_mut() {
            mouse.last = event;
        }
        match input.action {
            PointerAction::Down(button) => self.press(profile, button, event, input.screen, now),
            PointerAction::Up(button) => self.release(profile, button, event),
            PointerAction::Move if busy => self.follow(profile, input.screen, now),
            PointerAction::Move => {
                self.tell(profile, OverlayEvent::Pointer(event));
            }
            PointerAction::Lost => self.capture_lost(profile, now),
        }
    }

    fn press(&mut self, id: Guid, button: Button, event: PointerEvent, at: Point, now: Duration) {
        // A window that lost the mouse without the system saying so.
        if let Some(other) = self.mouse.map(|mouse| mouse.window).filter(|&w| w != id) {
            self.capture_lost(other, now);
        }
        match self.mouse.as_mut() {
            Some(mouse) => mouse.held |= bit(button),
            None => {
                self.desktop.capture(id);
                self.mouse = Some(Mouse {
                    window: id,
                    held: bit(button),
                    told: 0,
                    last: event,
                });
            }
        }
        if self.windows.get(&id).is_none_or(|w| w.drag.is_some()) {
            return;
        }
        // The border is outside what the original sees of the mouse (`WindowChrome`).
        let zone = self.zone(id, at);
        if zone != Zone::Inside {
            if button == Button::Left {
                let min = self.desktop.min_size();
                self.begin(id, now, |rect| Gesture::resizing(zone, rect, at, min));
            }
            return;
        }
        if let Some(mouse) = self.mouse.as_mut() {
            mouse.told |= bit(button);
        }
        let answer = self.tell(id, OverlayEvent::Pointer(event));
        let draggable = self.windows.get(&id).is_some_and(|w| w.profile.drag);
        if button == Button::Left && answer == Response::Pass && draggable {
            self.begin(id, now, |rect| Gesture::moving(rect, at));
        }
    }

    fn release(&mut self, id: Guid, button: Button, event: PointerEvent) {
        let Some(mouse) = self.mouse.as_mut().filter(|mouse| mouse.window == id) else {
            return;
        };
        let told = mouse.told & bit(button) != 0;
        mouse.held &= !bit(button);
        mouse.told &= !bit(button);
        let held = mouse.held;
        // What the window does with the mouse the program does not see, as with
        // `DragMove`.
        if self.windows.get(&id).is_some_and(|w| w.drag.is_some()) {
            if button == Button::Left {
                self.end(id);
            }
        } else if told {
            self.tell(id, OverlayEvent::Pointer(event));
        }
        if held == 0 {
            self.mouse = None;
            self.desktop.release_capture();
        }
    }

    /// The system took the mouse from a window while a button was down.
    pub fn capture_lost(&mut self, profile: Guid, _now: Duration) {
        let Some(mouse) = self.mouse.filter(|mouse| mouse.window == profile) else {
            return;
        };
        self.mouse = None;
        if self.windows.get(&profile).is_some_and(|w| w.drag.is_some()) {
            self.end(profile);
            return;
        }
        if mouse.told == 0 {
            return;
        }
        let lost = PointerEvent {
            action: PointerAction::Lost,
            ..mouse.last
        };
        self.tell(profile, OverlayEvent::Pointer(lost));
    }

    /// Forgets the mouse of a window that is going away.
    pub(super) fn drop_mouse(&mut self, profile: Guid) {
        if self.mouse.is_some_and(|mouse| mouse.window == profile) {
            self.mouse = None;
            self.desktop.release_capture();
        }
    }

    /// The keyboard of a window. During a drag the press of Esc gives it up and is not
    /// told.
    pub fn key(&mut self, profile: Guid, event: KeyEvent) {
        let Some(window) = self.windows.get(&profile) else {
            return;
        };
        if event.pressed && event.key == ESCAPE && window.drag.is_some() {
            self.cancel(profile);
            return;
        }
        self.tell(profile, OverlayEvent::Key(event));
    }
}
