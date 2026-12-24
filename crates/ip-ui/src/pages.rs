//! The pages and what they are drawn with.

mod about;
mod design;
mod home;
mod logs;
mod panels;
mod plugins;
mod profiles;
mod settings;
mod updates;

use eframe::egui::{ScrollArea, Ui};

pub(crate) use design::{DesignView, damaged_question, glow_question, leave, restore_question};
pub(crate) use panels::HotkeyForm;
pub(crate) use plugins::PluginsView;
pub(crate) use settings::remote::listed as settings_addresses;

use crate::app::View;
use crate::{AppState, Backend, Notice, Page};

/// What a page works with.
pub(crate) struct Screen<'a> {
    pub state: &'a mut AppState,
    pub view: &'a mut View,
    pub backend: &'a mut dyn Backend,
}

impl Screen<'_> {
    /// Tells the user something was not done, and why.
    pub(crate) fn fail(&mut self, title: &str, error: &dyn std::fmt::Display) {
        self.state.notify(Notice::error(title, error.to_string()));
    }
}

/// The page whose turn it is.
pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    match screen.state.page() {
        Page::Profiles => profiles::show(ui, screen),
        Page::Design => design::show(ui, screen),
        // It scrolls its text alone.
        Page::Logs => logs::show(ui, screen),
        page => {
            ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| scrolled(ui, screen, page));
        }
    }
}

/// The pages that scroll as a whole.
fn scrolled(ui: &mut Ui, screen: &mut Screen<'_>, page: Page) {
    match page {
        Page::Home => home::show(ui, screen),
        Page::Settings => settings::show(ui, screen),
        Page::UsbPanels => panels::show(ui, screen),
        Page::Plugins => plugins::show(ui, screen),
        Page::Updates => updates::show(ui, screen),
        Page::About => about::show(ui, screen),
        // Drawn by `show` itself.
        Page::Profiles | Page::Design | Page::Logs => {}
    }
}
