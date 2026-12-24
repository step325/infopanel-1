//! The plugins page (`PluginsPage.xaml`): the bundled ones, those of the user and the
//! catalogue.

mod card;
mod catalog;
mod entry;
mod module;
mod releases;
mod setting;
mod stopwatch;

use std::time::Duration;

use eframe::egui::{Color32, Ui};
use ip_plugins::Origin;

use crate::PluginRequest;
use crate::pages::Screen;
use crate::text::plugins as text;
use crate::widgets::{help, section};

/// The tab of the plugins of the user.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Installed,
    Discover,
}

/// What the page remembers.
#[derive(Debug, Default)]
pub(crate) struct PluginsView {
    tab: Tab,
    search: String,
    category: Option<ip_plugins::Category>,
}

fn import(screen: &mut Screen<'_>) {
    if let Some(zip) = screen.backend.pick_file(&["zip"]) {
        screen.state.ask_plugins(PluginRequest::Import { zip });
    }
}

fn header(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.heading(text::HEADING);
    ui.colored_label(Color32::ORANGE, text::WARNING);
    help(ui, text::DEVELOP);
    for note in &screen.state.plugins.notes {
        ui.colored_label(Color32::ORANGE, note);
    }
    ui.horizontal(|ui| {
        if ui.button(text::IMPORT).clicked() {
            import(screen);
        }
        if ui.button(text::OPEN_FOLDER).clicked() {
            screen.backend.open_folder(&screen.state.plugins.folder);
        }
    });
}

fn cards(ui: &mut Ui, screen: &mut Screen<'_>, origin: Origin) {
    // A copy is drawn: what the user does is written through the state.
    let cards = screen.state.plugins.cards.iter();
    let cards: Vec<_> = cards
        .filter(|card| card.package.origin == origin)
        .cloned()
        .collect();
    for card in &cards {
        ui.push_id(&card.package.state_key, |ui| card::show(ui, screen, card));
    }
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    // The program refreshes the consumption every second.
    ui.ctx().request_repaint_after(Duration::from_secs(1));
    header(ui, screen);
    section(ui, text::BUNDLED);
    cards(ui, screen, Origin::Bundled);
    section(ui, text::USER);
    let tab = &mut screen.view.plugins.tab;
    ui.horizontal(|ui| {
        ui.selectable_value(tab, Tab::Installed, text::INSTALLED_TAB);
        ui.selectable_value(tab, Tab::Discover, text::DISCOVER_TAB);
    });
    match screen.view.plugins.tab {
        Tab::Installed => cards(ui, screen, Origin::External),
        Tab::Discover => catalog::show(ui, screen),
    }
}
