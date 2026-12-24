//! A monitor as the system describes it.

use ip_model::TargetWindow;

/// The DPI of a monitor without scaling.
const PLAIN_DPI: u32 = 96;

/// A rectangle of the virtual desktop, in physical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

/// One monitor of the desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    /// Name the system gives it, such as `\\.\DISPLAY2`.
    pub device_name: String,
    /// Name the monitor declares, such as `LG ULTRAWIDE`.
    pub friendly_name: Option<String>,
    /// The whole of it.
    pub bounds: Rect,
    /// What the taskbar leaves free.
    pub work_area: Rect,
    /// Dots per inch of its scaling: 96 at 100%.
    pub dpi: u32,
    /// The main monitor of the desktop.
    pub primary: bool,
}

impl Monitor {
    /// The scaling: 1.0 at 100%.
    pub fn scale(&self) -> f64 {
        f64::from(self.dpi) / f64::from(PLAIN_DPI)
    }

    /// What a profile saves to remember this monitor.
    pub fn target_window(&self) -> TargetWindow {
        TargetWindow {
            x: self.bounds.x,
            y: self.bounds.y,
            width: self.bounds.width,
            height: self.bounds.height,
            device_name: Some(self.device_name.clone()),
            ..TargetWindow::default()
        }
    }
}
