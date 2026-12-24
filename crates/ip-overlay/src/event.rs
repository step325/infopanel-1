//! What a window tells the program: the mouse and the keyboard, for the editor, and what
//! the user did to the window, to be saved in the profile.

use ip_model::{Guid, TargetWindow};

use crate::Point;

/// A button of the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The main button: drags the selection, else the window.
    Left,
    /// The wheel button, which selects on the overlay.
    Middle,
    /// The other one.
    Right,
}

/// The modifier buttons of the keyboard held down, each side apart: the original reads
/// only the left Ctrl and Shift to add to a selection (`DisplayWindow.xaml.cs:1013`) and
/// either Shift to keep a drag on one axis (`:1048`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Left Shift.
    pub left_shift: bool,
    /// Right Shift.
    pub right_shift: bool,
    /// Left Ctrl.
    pub left_ctrl: bool,
    /// Right Ctrl.
    pub right_ctrl: bool,
    /// Either Alt.
    pub alt: bool,
}

impl Modifiers {
    /// Either Shift is held.
    pub fn shift(self) -> bool {
        self.left_shift || self.right_shift
    }

    /// Either Ctrl is held.
    pub fn ctrl(self) -> bool {
        self.left_ctrl || self.right_ctrl
    }

    /// A press adds to the selection, as the original decides it.
    pub fn extends(self) -> bool {
        self.left_ctrl || self.left_shift
    }
}

/// What the mouse did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerAction {
    /// A button went down.
    Down(Button),
    /// The pointer moved.
    Move,
    /// A button was let go.
    Up(Button),
    /// The window lost the mouse while a button was down: no release will come.
    Lost,
}

/// The mouse on a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerEvent {
    /// What happened.
    pub action: PointerAction,
    /// Where, in pixels of the profile; outside it while a button is held there.
    pub at: Point,
    /// The modifiers held.
    pub modifiers: Modifiers,
}

/// A key the window received. The original acts on release (`Window_KeyUp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// Which key.
    pub key: Key,
    /// Down, or let go.
    pub pressed: bool,
    /// The modifiers held.
    pub modifiers: Modifiers,
}

/// A key of the keyboard: those the editor of the original answers to by name, the
/// others by their Windows virtual key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Delete.
    Delete,
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// Any other key.
    Other(u16),
}

impl Key {
    /// The one with this Windows virtual code.
    pub fn from_virtual(code: u16) -> Self {
        match code {
            0x25 => Self::Left,
            0x26 => Self::Up,
            0x27 => Self::Right,
            0x28 => Self::Down,
            0x2E => Self::Delete,
            other => Self::Other(other),
        }
    }
}

/// Where the user left a window, in the terms a profile saves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// The monitor under the corner of the window.
    pub target_window: Option<TargetWindow>,
    /// Pixels from the left edge of that monitor.
    pub window_x: i32,
    /// Pixels from its top edge.
    pub window_y: i32,
}

/// What happened to the window of a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayEvent {
    /// The mouse, for the editor.
    Pointer(PointerEvent),
    /// The keyboard, for the editor.
    Key(KeyEvent),
    /// The user moved the window: save it in the profile.
    Moved(Placed),
    /// The user resized the window: save it in the profile.
    Resized {
        /// New width of the profile.
        width: i32,
        /// New height.
        height: i32,
    },
    /// The window is on the screen.
    Shown,
    /// The monitor of the profile is not there: the window waits for it.
    Hidden,
    /// The user closed the window (Alt+F4); it is gone until it is opened again.
    Closed,
    /// The window could not be made or drawn, or the monitors could not be listed. A
    /// failure to draw is told once until a drawing succeeds.
    Failed(String),
}

/// The answer to an event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Response {
    /// The window does what it does by itself.
    #[default]
    Pass,
    /// The program has taken the event: a left press does not drag the window.
    Consumed,
}

/// Who hears from the windows. Called on the window thread: it must not block, nor wait
/// for that thread.
pub trait Listener: Send {
    /// Something happened on the window of `profile`. The answer matters for a
    /// [`PointerAction::Down`] of the left button, where [`Response::Consumed`] keeps
    /// the window still, as a selection does in the original.
    fn event(&mut self, profile: Guid, event: &OverlayEvent) -> Response;

    /// The windows were asked from outside to close, as `taskkill` without `/F` asks:
    /// the program is to end in order. Same thread and rules as
    /// [`event`](Listener::event).
    fn close_requested(&mut self) {}
}
