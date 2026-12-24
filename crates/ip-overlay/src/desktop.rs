//! What the windows ask of the system. The Windows module implements it; the tests use a
//! made up desktop.

use ip_frame::Frame;
use ip_model::Guid;
use ip_platform::{Monitor, Rect};

use crate::OverlayError;

/// The windows of the system, each named by the profile it shows. Rectangles are in
/// physical pixels of the virtual desktop. A call for a window that does not exist does
/// nothing.
pub trait Desktop {
    /// The monitors connected now.
    fn monitors(&mut self) -> Result<Vec<Monitor>, OverlayError>;

    /// Makes a hidden window.
    fn create(&mut self, window: Guid, topmost: bool) -> Result<(), OverlayError>;

    /// Removes a window.
    fn destroy(&mut self, window: Guid);

    /// Shows a window above the others of its kind, without giving it the focus.
    fn show(&mut self, window: Guid);

    /// Hides a window.
    fn hide(&mut self, window: Guid);

    /// Keeps a window above the others, or stops doing it, without giving it the focus.
    fn set_topmost(&mut self, window: Guid, topmost: bool);

    /// Moves and sizes a window, leaving its picture.
    fn place(&mut self, window: Guid, rect: Rect);

    /// Moves, sizes and redraws a window at once; `frame` is drawn from its corner, cut
    /// or completed with transparency to fill `rect`.
    fn present(&mut self, window: Guid, rect: Rect, frame: &Frame) -> Result<(), OverlayError>;

    /// Sends the mouse to a window until it is released, wherever the pointer goes.
    fn capture(&mut self, window: Guid);

    /// Gives the mouse back.
    fn release_capture(&mut self);

    /// Dots per inch of the monitor a window is on: 96 at 100%.
    fn dpi(&mut self, window: Guid) -> u32;

    /// The smallest width and height the system lets the user resize a window to.
    fn min_size(&mut self) -> (i32, i32);
}
