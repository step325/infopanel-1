//! One plugin of the catalogue: whether it is installed, and its releases.

use eframe::egui::{Button, Ui};
use ip_plugins::{
    Origin, PluginPackage, RegistryEntry, Release, Status, latest_release, status_of,
};

use super::releases;
use crate::dialog::Dialog;
use crate::pages::Screen;
use crate::state::Loading;
use crate::text::plugins as text;

fn about(ui: &mut Ui, entry: &RegistryEntry) {
    ui.strong(&entry.name);
    let category = text::category(entry.category);
    ui.weak(text::author(entry.author(), category));
    ui.label(&entry.description);
}

fn latest<'a>(screen: &'a Screen<'_>, repo: &str) -> Option<&'a Release> {
    match screen.state.plugins.catalog.releases.get(repo)? {
        Loading::Ready(releases) => latest_release(releases),
        _ => None,
    }
}

/// Whether the program is working on the folder of the plugin.
fn busy(screen: &Screen<'_>, repo: &str, package: &PluginPackage) -> bool {
    let plugins = &screen.state.plugins;
    let of_folder = |card: &crate::PluginCard| card.package.state_key == package.state_key;
    plugins.catalog.installing.contains(repo)
        || plugins
            .cards
            .iter()
            .any(|card| of_folder(card) && card.busy)
}

/// The version installed, the update there is and the removal, which waits while `busy`.
fn installed(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    package: &PluginPackage,
    status: &Status,
    busy: bool,
) {
    match status {
        Status::UpdateAvailable { installed, latest } => {
            ui.label(text::update_available(installed, latest));
        }
        _ => {
            let version = package
                .info
                .as_ref()
                .and_then(|info| info.version.as_deref());
            ui.label(text::installed_version(version));
        }
    }
    let remove = Button::new(text::UNINSTALL);
    if package.origin == Origin::External && ui.add_enabled(!busy, remove).clicked() {
        screen.view.dialog = Some(Dialog::Uninstall {
            key: package.state_key.clone(),
            name: package.display_name().to_owned(),
        });
    }
}

pub(super) fn show(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    entry: &RegistryEntry,
    packages: &[PluginPackage],
) {
    let package = ip_plugins::installed_package(entry, packages);
    // Only the installed ones: GitHub answers few questions an hour.
    if package.is_some()
        && !screen
            .state
            .plugins
            .catalog
            .releases
            .contains_key(&entry.repo)
    {
        screen.state.load_releases(&entry.repo);
    }
    ui.group(|ui| {
        about(ui, entry);
        let status = status_of(entry, packages, latest(screen, &entry.repo));
        let busy = package.is_some_and(|package| busy(screen, &entry.repo, package));
        if let Some(package) = package {
            installed(ui, screen, package, &status, busy);
        }
        releases::show(ui, screen, entry, &status, busy);
        if ui.button(text::GITHUB).clicked() {
            let page = format!("https://github.com/{}", entry.repo);
            screen.backend.open_link(&page);
        }
    });
}
