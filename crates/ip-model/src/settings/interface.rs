//! Settings of the main window and of the startup.

use crate::item::slot::Slot;

/// Main window and startup.
#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceSettings {
    /// Width of the main window.
    pub ui_width: f32,
    /// Height of the main window.
    pub ui_height: f32,
    /// Zoom of the interface.
    pub ui_scale: f32,
    /// 0 light, 1 dark; anything else is light.
    pub app_theme: i32,
    /// Side menu open.
    pub is_pane_open: bool,
    /// Starts at logon.
    pub auto_start: bool,
    /// Seconds to wait then.
    pub auto_start_delay: i32,
    /// Starts minimized.
    pub start_minimized: bool,
    /// Minimized means hidden in the tray.
    pub minimize_to_tray: bool,
    /// Closing the window only minimizes it.
    pub close_to_minimize: bool,
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        Self {
            ui_width: 1300.0,
            ui_height: 900.0,
            ui_scale: 1.0,
            app_theme: 1,
            is_pane_open: true,
            auto_start: false,
            auto_start_delay: 5,
            start_minimized: false,
            minimize_to_tray: true,
            close_to_minimize: false,
        }
    }
}

impl InterfaceSettings {
    pub(super) const NAMES: &'static [&'static str] = &[
        "UiWidth",
        "UiHeight",
        "UiScale",
        "AppTheme",
        "IsPaneOpen",
        "AutoStart",
        "AutoStartDelay",
        "StartMinimized",
        "MinimizeToTray",
        "CloseToMinimize",
    ];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "UiWidth" => Slot::Field(&mut self.ui_width),
            "UiHeight" => Slot::Field(&mut self.ui_height),
            "UiScale" => Slot::Field(&mut self.ui_scale),
            "AppTheme" => Slot::Int(&mut self.app_theme),
            "IsPaneOpen" => Slot::Bool(&mut self.is_pane_open),
            "AutoStart" => Slot::Bool(&mut self.auto_start),
            "AutoStartDelay" => Slot::Int(&mut self.auto_start_delay),
            "StartMinimized" => Slot::Bool(&mut self.start_minimized),
            "MinimizeToTray" => Slot::Bool(&mut self.minimize_to_tray),
            "CloseToMinimize" => Slot::Bool(&mut self.close_to_minimize),
            _ => return None,
        })
    }
}
