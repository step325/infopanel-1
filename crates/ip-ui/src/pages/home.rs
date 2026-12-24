//! The welcome page (`HomePage.xaml`), without the links of the original author to its
//! store page, donations and communities.

use eframe::egui::{RichText, Ui};

use crate::Page;
use crate::pages::Screen;
use crate::text::{GUIDE_URL, menu};
use crate::widgets::tiles;

const CARDS: [(Page, &str); 6] = [
    (Page::Profiles, menu::PROFILES_CARD),
    (Page::Design, menu::DESIGN_CARD),
    (Page::Updates, menu::UPDATES_CARD),
    (Page::Plugins, menu::PLUGINS_CARD),
    (Page::Settings, menu::SETTINGS_CARD),
    (Page::About, menu::ABOUT_CARD),
];

/// A card with its frame and margins.
const TILE_WIDTH: f32 = 276.0;

/// A card with a title that is its button; true when pressed.
fn card(ui: &mut Ui, title: &str, description: &str) -> bool {
    ui.group(|ui| {
        ui.set_width(260.0);
        ui.set_height(70.0);
        ui.vertical(|ui| {
            let pressed = ui.button(RichText::new(title).strong()).clicked();
            ui.label(description);
            pressed
        })
        .inner
    })
    .inner
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.add_space(24.0);
    ui.heading(menu::WELCOME);
    ui.label(menu::TAGLINE);
    ui.add_space(24.0);
    // The guide has no page: it opens in the browser.
    let guide = (None, menu::GUIDE, menu::GUIDE_CARD);
    let pages = CARDS.map(|(page, description)| (Some(page), page.title(), description));
    let cards: Vec<_> = pages.into_iter().chain([guide]).collect();
    tiles(ui, TILE_WIDTH, &cards, |ui, (page, title, description)| {
        if card(ui, title, description) {
            match page {
                Some(page) => screen.state.go_to(*page),
                None => screen.backend.open_link(GUIDE_URL),
            }
        }
    });
}
