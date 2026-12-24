//! A desktop that only writes down what it is asked.

use ip_frame::Frame;
use ip_model::Guid;
use ip_overlay::{Desktop, OverlayError};
use ip_platform::{Monitor, Rect};

use super::{MAIN, SIDE};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Create(Guid, bool),
    Destroy(Guid),
    Show(Guid),
    Hide(Guid),
    Topmost(Guid, bool),
    Place(Rect),
    /// The rectangle and the first byte of the frame.
    Present(Rect, u8),
    Capture(Guid),
    Release,
}

pub fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub fn monitor(name: &str, bounds: Rect) -> Monitor {
    Monitor {
        device_name: name.to_owned(),
        friendly_name: None,
        bounds,
        work_area: bounds,
        dpi: 96,
        primary: name == MAIN,
    }
}

pub struct FakeDesktop {
    pub calls: Vec<Call>,
    pub monitors: Vec<Monitor>,
    pub dpi: u32,
    pub refuse_windows: bool,
    pub refuse_frames: bool,
    pub refuse_monitors: bool,
}

impl FakeDesktop {
    pub fn new() -> Self {
        Self {
            calls: Vec::new(),
            monitors: vec![
                monitor(MAIN, rect(0, 0, 1920, 1080)),
                monitor(SIDE, rect(1920, 0, 1280, 1024)),
            ],
            dpi: 96,
            refuse_windows: false,
            refuse_frames: false,
            refuse_monitors: false,
        }
    }
}

impl Desktop for FakeDesktop {
    fn monitors(&mut self) -> Result<Vec<Monitor>, OverlayError> {
        if self.refuse_monitors {
            return Err(OverlayError::Unsupported);
        }
        Ok(self.monitors.clone())
    }

    fn create(&mut self, window: Guid, topmost: bool) -> Result<(), OverlayError> {
        if self.refuse_windows {
            return Err(OverlayError::Unsupported);
        }
        self.calls.push(Call::Create(window, topmost));
        Ok(())
    }

    fn destroy(&mut self, window: Guid) {
        self.calls.push(Call::Destroy(window));
    }

    fn show(&mut self, window: Guid) {
        self.calls.push(Call::Show(window));
    }

    fn hide(&mut self, window: Guid) {
        self.calls.push(Call::Hide(window));
    }

    fn set_topmost(&mut self, window: Guid, topmost: bool) {
        self.calls.push(Call::Topmost(window, topmost));
    }

    fn place(&mut self, _window: Guid, rect: Rect) {
        self.calls.push(Call::Place(rect));
    }

    fn present(&mut self, _window: Guid, rect: Rect, frame: &Frame) -> Result<(), OverlayError> {
        if self.refuse_frames {
            return Err(OverlayError::Unsupported);
        }
        self.calls.push(Call::Present(rect, frame.data()[0]));
        Ok(())
    }

    fn capture(&mut self, window: Guid) {
        self.calls.push(Call::Capture(window));
    }

    fn release_capture(&mut self) {
        self.calls.push(Call::Release);
    }

    fn dpi(&mut self, _window: Guid) -> u32 {
        self.dpi
    }

    fn min_size(&mut self) -> (i32, i32) {
        (136, 39)
    }
}
