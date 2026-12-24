//! The properties of one profile. A change is live: its window follows, and only "Save"
//! writes it.

use eframe::egui::{ScrollArea, Ui};
use ip_model::Guid;

use crate::pages::Screen;
use crate::pages::profiles::{appearance, placement};
use crate::text::{dialogs, profiles as text};
use crate::{Change, Notice};

fn save(screen: &mut Screen<'_>, guid: Guid) {
    match screen.state.save_profile(guid) {
        Ok(()) => {
            let name = screen.state.profile(&guid).map(|p| p.name.clone());
            let notice = Notice::success(text::SAVED, name.unwrap_or_default());
            screen.state.notify(notice);
        }
        Err(error) => screen.fail(dialogs::SAVE_FAILED, &error),
    }
}

fn revert(screen: &mut Screen<'_>, guid: Guid) {
    match screen.state.revert_profile(guid) {
        Ok(true) => {}
        Ok(false) => {
            let notice = Notice::info(text::NOT_REVERTED, text::NOT_REVERTED_MESSAGE);
            screen.state.notify(notice);
        }
        Err(error) => screen.fail(dialogs::SAVE_FAILED, &error),
    }
}

/// The fields; what they changed is handed to the state at once.
fn fields(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    let Some(before) = screen.state.profile(&guid).cloned() else {
        return;
    };
    let mut profile = before.clone();
    placement::show(ui, screen, &mut profile);
    appearance::show(ui, screen, &mut profile);
    if profile == before {
        return;
    }
    if let Some(session) = screen.state.sessions.get_mut(&guid) {
        session.set_profile(profile.clone());
    }
    if let Some(stored) = screen.state.profile_mut(&guid) {
        *stored = profile;
        screen.state.record(Change::Profile(guid));
    }
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    if ui.button(text::CLOSE).clicked() {
        screen.view.detail_open = false;
        return;
    }
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        // Another profile starts with fresh controls.
        ui.push_id(guid, |ui| fields(ui, screen, guid));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button(text::SAVE).clicked() {
                save(screen, guid);
            }
            if ui.button(text::REVERT).clicked() {
                revert(screen, guid);
            }
        });
    });
}
