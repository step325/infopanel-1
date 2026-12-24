//! The releases of an entry: what is new, and the button that installs the latest.

use eframe::egui::{Button, CollapsingHeader, Ui};
use ip_plugins::{RegistryEntry, Release, Status, latest_release};

use crate::pages::Screen;
use crate::state::Loading;
use crate::text::plugins as text;
use crate::updates::notes;

/// The notes of the release that is installed, `latest`, and those of the others, the
/// test releases among them.
fn changes(ui: &mut Ui, releases: &[Release], latest: &Release) {
    CollapsingHeader::new(text::WHATS_NEW).show(ui, |ui| notes::show(ui, &latest.changelog));
    let others = releases.iter().filter(|release| *release != latest);
    let mut others = others.peekable();
    if others.peek().is_none() {
        return;
    }
    CollapsingHeader::new(text::PREVIOUS).show(ui, |ui| {
        for release in others {
            let name = text::release_name(&release.version, release.prerelease);
            ui.strong(text::dated(&name, &release.published_at));
            notes::show(ui, &release.changelog);
        }
    });
}

/// The releases once they have arrived; before, how to ask for them.
fn arrived(ui: &mut Ui, screen: &mut Screen<'_>, repo: &str) -> Option<Vec<Release>> {
    let known = screen.state.plugins.catalog.releases.get(repo).cloned();
    match known {
        None => {
            if ui.button(text::SHOW_RELEASES).clicked() {
                screen.state.load_releases(repo);
            }
        }
        Some(Loading::Waiting) => {
            ui.label(text::LOADING_RELEASES);
        }
        Some(Loading::Failed(reason)) => {
            ui.label(reason);
            if ui.button(text::RETRY).clicked() {
                screen.state.load_releases(repo);
            }
        }
        Some(Loading::Ready(releases)) => return Some(releases),
    }
    None
}

pub(super) fn show(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    entry: &RegistryEntry,
    status: &Status,
    busy: bool,
) {
    let Some(releases) = arrived(ui, screen, &entry.repo) else {
        return;
    };
    let Some(latest) = latest_release(&releases) else {
        ui.label(text::NO_DOWNLOAD);
        return;
    };
    let version = text::latest(&latest.version);
    ui.label(text::dated(&version, &latest.published_at));
    changes(ui, &releases, latest);
    let label = match status {
        Status::NotInstalled => text::INSTALL,
        Status::UpdateAvailable { .. } => text::UPDATE,
        Status::Installed => return,
    };
    if screen
        .state
        .plugins
        .catalog
        .installing
        .contains(&entry.repo)
    {
        ui.label(text::INSTALLING);
    } else if ui.add_enabled(!busy, Button::new(label)).clicked() {
        screen
            .state
            .install_plugin(entry.clone(), latest.clone(), None);
    }
}
