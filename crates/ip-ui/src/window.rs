//! What the main window does when it is closed, minimized or called back
//! (`MainWindow.xaml.cs:86-108`, `:150-160`, `:177-214`, `:280-318`).

#[cfg(test)]
mod tests;

use eframe::egui::{Context, IconData, ViewportBuilder, ViewportCommand};
use ip_model::InterfaceSettings;

use crate::AppState;
use crate::state::WindowRequest;
use crate::text::menu;

/// The smallest window of the original once drawn.
pub(crate) const MIN_SIZE: [f32; 2] = [900.0, 600.0];

/// What the system says about the window.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Facts {
    pub close_requested: bool,
    pub minimized: bool,
    pub maximized: bool,
    /// Inner size at scale 1, the unit of `UiWidth` and `UiHeight`.
    pub size: Option<[f32; 2]>,
}

impl Facts {
    /// What the last frame said.
    pub(crate) fn read(ctx: &Context) -> Self {
        let zoom = ctx.zoom_factor();
        ctx.input(|input| {
            let viewport = input.viewport();
            Self {
                close_requested: viewport.close_requested(),
                minimized: viewport.minimized == Some(true),
                maximized: viewport.maximized == Some(true),
                size: viewport
                    .inner_rect
                    .map(|rect| [rect.width() * zoom, rect.height() * zoom]),
            }
        })
    }
}

/// Whether closing the window leaves the program running: as the settings say, and
/// without an icon to come back from while some overlay is open.
pub(crate) fn stays(settings: &InterfaceSettings, overlays_shown: bool, tray: bool) -> bool {
    settings.close_to_minimize || (overlays_shown && !tray)
}

/// What has been asked of the window so far.
#[derive(Debug, Default)]
pub(crate) struct Window {
    started: bool,
    was_minimized: bool,
    /// The last round found it minimized for the first time.
    just_minimized: bool,
    hidden: bool,
    exiting: bool,
    /// Leaving was asked with no notice.
    at_once: bool,
    /// There was an icon at the last round.
    had_tray: bool,
    /// Some overlay is open: without an icon a closed window could not come back.
    pub(crate) overlays_shown: bool,
}

impl Window {
    /// Hidden in the notification area.
    pub(crate) fn hidden(&self) -> bool {
        self.hidden
    }

    /// Whether leaving is not to draw a notice first.
    pub(crate) fn at_once(&self) -> bool {
        self.at_once
    }

    /// The commands of a request of the interface, which takes the round for itself.
    fn asked(&mut self, request: WindowRequest) -> Vec<ViewportCommand> {
        match request {
            WindowRequest::Exit | WindowRequest::Leave => {
                self.exiting = true;
                self.at_once = request == WindowRequest::Leave;
                vec![ViewportCommand::Close]
            }
            WindowRequest::Show => {
                self.hidden = false;
                // The system may still say "minimized" for a frame.
                self.was_minimized = true;
                vec![
                    ViewportCommand::Visible(true),
                    ViewportCommand::Minimized(false),
                    ViewportCommand::Focus,
                ]
            }
        }
    }

    /// The commands that follow from what happened. `tray` says whether there is an
    /// icon to come back from: without one the window is never hidden, and one that
    /// is goes back to the taskbar.
    pub(crate) fn update(
        &mut self,
        facts: Facts,
        settings: &InterfaceSettings,
        tray: bool,
        request: Option<WindowRequest>,
    ) -> Vec<ViewportCommand> {
        let first = !std::mem::replace(&mut self.started, true);
        let came = tray && !self.had_tray;
        self.had_tray = tray;
        self.just_minimized = false;
        if let Some(asked) = request {
            return self.asked(asked);
        }
        let mut commands = Vec::new();
        if self.hidden && !tray {
            self.hidden = false;
            commands.push(ViewportCommand::Visible(true));
        }
        if first && settings.start_minimized {
            commands.push(ViewportCommand::Minimized(true));
        }
        let stays = stays(settings, self.overlays_shown, tray);
        if facts.close_requested && !self.exiting && stays {
            commands.push(ViewportCommand::CancelClose);
            commands.push(ViewportCommand::Minimized(true));
        }
        self.just_minimized = facts.minimized && !self.was_minimized;
        self.was_minimized = facts.minimized;
        // Also an icon that comes late, as at logon, takes a window already minimized.
        let late = came && facts.minimized && !self.hidden;
        if (self.just_minimized || late) && settings.minimize_to_tray && tray {
            self.hidden = true;
            commands.push(ViewportCommand::Visible(false));
        }
        commands
    }

    /// Whether the last [`Window::update`] saw the window become minimized.
    pub(crate) fn just_minimized(&self) -> bool {
        self.just_minimized
    }

    /// Keeps the size of a window in its normal state, and says whether it changed.
    pub(crate) fn remember(&self, facts: Facts, settings: &mut InterfaceSettings) -> bool {
        let normal = !facts.minimized && !facts.maximized && !self.hidden;
        let large = |size: &[f32; 2]| size[0] >= MIN_SIZE[0] && size[1] >= MIN_SIZE[1];
        let Some([width, height]) = facts.size.filter(large).filter(|_| normal) else {
            return false;
        };
        let moved = |old: f32, new: f32| (old - new).abs() >= 1.0;
        let changed = moved(settings.ui_width, width) || moved(settings.ui_height, height);
        if changed {
            (settings.ui_width, settings.ui_height) = (width, height);
        }
        changed
    }
}

/// The icon of the original: the largest image of its file, which is a PNG.
fn icon() -> Option<IconData> {
    let image = ip_platform::icon_image(ip_platform::ORIGINAL_ICON, 256)?;
    eframe::icon_data::from_png_bytes(image).ok()
}

/// The window as it is opened: the saved size, never below the smallest.
pub(crate) fn viewport(state: &AppState) -> ViewportBuilder {
    let settings = &state.settings.ui;
    // `max` also replaces what is not a number.
    let size = [
        settings.ui_width.max(MIN_SIZE[0]),
        settings.ui_height.max(MIN_SIZE[1]),
    ];
    let window = ViewportBuilder::default()
        .with_title(format!("{} - v{}", menu::APP_NAME, state.version))
        .with_inner_size(size)
        .with_min_inner_size(MIN_SIZE);
    match icon() {
        Some(icon) => window.with_icon(icon),
        None => window,
    }
}
