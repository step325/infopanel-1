//! The Discover tab: the plugins of `plugins.json`, filtered.

use eframe::egui::Ui;
use ip_plugins::RegistryEntry;

use super::entry;
use crate::pages::Screen;
use crate::state::Loading;
use crate::text::plugins as text;
use crate::widgets::{choice, text_box};

fn filters(ui: &mut Ui, screen: &mut Screen<'_>) {
    let view = &mut screen.view.plugins;
    text_box(ui, text::SEARCH, &mut view.search, usize::MAX);
    let name = |of: Option<_>| of.map_or(text::ALL, text::category).to_owned();
    let shown = name(view.category);
    let all = std::iter::once(None).chain(text::CATEGORIES.map(Some));
    let options = all.map(|of| (of, name(of)));
    choice(ui, text::CATEGORY, &mut view.category, shown, options);
}

/// The entries the filters leave, by name.
fn filtered(screen: &Screen<'_>, entries: &[RegistryEntry]) -> Vec<RegistryEntry> {
    let view = &screen.view.plugins;
    let wanted = view.search.to_lowercase();
    let holds = |text: &str| text.to_lowercase().contains(&wanted);
    let mut kept: Vec<_> = entries
        .iter()
        .filter(|entry| view.category.is_none_or(|of| entry.category == of))
        .filter(|entry| holds(&entry.name) || holds(&entry.description))
        .cloned()
        .collect();
    kept.sort_by_key(|entry| entry.name.to_lowercase());
    kept
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    if screen.state.plugins.catalog.registry.is_none() {
        screen.state.load_catalog();
    }
    let entries = match &screen.state.plugins.catalog.registry {
        Some(Loading::Ready(entries)) => entries.clone(),
        Some(Loading::Failed(reason)) => {
            ui.label(reason);
            if ui.button(text::RETRY).clicked() {
                screen.state.load_catalog();
            }
            return;
        }
        _ => {
            ui.label(text::LOADING);
            return;
        }
    };
    filters(ui, screen);
    let cards = screen.state.plugins.cards.iter();
    let packages: Vec<_> = cards.map(|card| card.package.clone()).collect();
    for of in filtered(screen, &entries) {
        ui.push_id(of.repo.clone(), |ui| {
            entry::show(ui, screen, &of, &packages)
        });
    }
}
