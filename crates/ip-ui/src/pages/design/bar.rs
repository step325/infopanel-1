//! The line above the page: which profile is edited, its size and position, and whether
//! it is shown.

use eframe::egui::{ComboBox, Ui};
use ip_model::Guid;

use crate::pages::Screen;
use crate::text::{design as text, dialogs};

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    let Some(profile) = screen.state.profile(&guid) else {
        return;
    };
    let name = profile.name.clone();
    let size = format!("W: {}, H: {}", profile.width, profile.height);
    let position = format!("X: {}, Y: {}", profile.window_x, profile.window_y);
    let mut active = profile.active;
    let mut chosen = guid;
    ui.horizontal(|ui| {
        ComboBox::from_label(text::PROFILE)
            .selected_text(name)
            .show_ui(ui, |ui| {
                for other in screen.state.known_profiles() {
                    ui.selectable_value(&mut chosen, other.guid, &other.name);
                }
            });
        ui.label(size);
        ui.label(position);
        if ui.checkbox(&mut active, text::ACTIVE).changed()
            && let Err(error) = screen.state.set_profile_active(guid, active)
        {
            screen.fail(dialogs::SAVE_FAILED, &error);
        }
    });
    if chosen != guid {
        screen.state.select(chosen);
    }
}
