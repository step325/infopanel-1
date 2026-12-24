//! The windows that show the profiles on the desktop (`DisplayWindow.xaml.cs`,
//! `DisplayWindowManager.cs`): without border, out of Alt+Tab, above the others when the
//! profile asks, transparent pixel by pixel, so that a click where nothing is drawn goes
//! to what is below.
//!
//! One thread, held by [`Overlays`], owns them all. Each takes the pictures of its
//! profile from a [`FrameSource`] and tells a [`Listener`] what the user does: the mouse
//! and the keyboard for the editor, the new position and size to be saved.
//!
//! The rules are plain code, the [`Engine`] over a [`Desktop`], tried on Linux with a
//! made up desktop. Only the `cfg(windows)` module calls the system.
//!
//! Sizes and positions are physical pixels: the thread is aware of the DPI of each
//! monitor, so a profile keeps its size on all of them.
//!
//! Where this differs from the original, on purpose:
//!
//! - a window does not take the focus when it opens;
//! - a window hidden because its monitor was missing is shown when the monitor is back;
//! - a click that moves nothing does not rewrite the monitor of the profile;
//! - a resize from the left or the top saves the new position too;
//! - when a profile cannot be resized its border drags the window and passes the clicks
//!   on, where the original answers to nothing there;
//! - a new place or size, or a change of the monitors, that arrives during a drag waits
//!   for the release, where the original moves the window under the pointer;
//! - a window left where its monitor was, missing at the release and hidden as in the
//!   original, keeps that monitor in its profile, where the original saves the nearest
//!   one;
//! - there is no OpenGL mode: a profile that asks for it is transparent like the others.
//!
//! "Fill screen" is not a command of these windows: `ip_platform::fill` changes the
//! profile, which is then handed to [`Overlays::update`].

mod compose;
mod desktop;
mod engine;
mod error;
mod event;
mod geometry;
mod gesture;
mod handle;
mod source;
mod window;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

pub use compose::compose;
pub use desktop::Desktop;
pub use engine::{Engine, PointerInput};
pub use error::OverlayError;
pub use event::{
    Button, Key, KeyEvent, Listener, Modifiers, OverlayEvent, Placed, PointerAction, PointerEvent,
    Response,
};
pub use geometry::{MAX_SIDE, Point, Zone, border_width, zone_at};
pub use gesture::Gesture;
pub use handle::{Command, Overlays, Ready, Waker};
pub use source::{FrameSource, SourceFrame};
