//! The questions of the plugins page.

use eframe::egui::Ui;

use super::question;
use crate::pages::Screen;
use crate::text::{dialogs, plugins as text};
use crate::{PluginReplacement, PluginRequest};

pub(super) fn uninstall(ui: &mut Ui, screen: &mut Screen<'_>, key: &str, name: &str) -> bool {
    ui.heading(text::UNINSTALL_TITLE);
    ui.label(text::uninstall_message(name));
    let answer = question(ui, text::UNINSTALL, dialogs::CANCEL);
    if answer == Some(true) {
        let key = key.to_owned();
        screen.state.ask_plugins(PluginRequest::Uninstall { key });
    }
    answer.is_none()
}

pub(super) fn replace(ui: &mut Ui, screen: &mut Screen<'_>, asked: &PluginReplacement) -> bool {
    ui.heading(text::REPLACE_TITLE);
    ui.label(text::replace_message(&asked.folder, asked.hub.as_deref()));
    let answer = question(ui, text::REPLACE, dialogs::CANCEL);
    if answer == Some(true) {
        let (entry, release) = (asked.entry.clone(), asked.release.clone());
        screen
            .state
            .install_plugin(entry, release, Some(asked.folder.clone()));
    }
    answer.is_none()
}
