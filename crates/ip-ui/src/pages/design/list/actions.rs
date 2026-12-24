//! The buttons over the list: order, duplicate and delete, save, undo and reload, and
//! the switches of the profile (`DisplayItems.xaml:176-482`).

use eframe::egui::{Button, Checkbox, Ui};
use ip_dotnet::format_date_time;
use ip_editor::{AutosaveState, EditSession, ListEnd, ListStep, same_value};
use ip_model::{Guid, Profile};

use crate::number;
use crate::pages::Screen;
use crate::text::{design as text, dialogs, profiles};

/// A button that says what it does when pointed at.
fn button(ui: &mut Ui, enabled: bool, label: &str, hint: &str) -> bool {
    ui.add_enabled(enabled, Button::new(label))
        .on_hover_text(hint)
        .clicked()
}

fn ordering(ui: &mut Ui, session: &mut EditSession) {
    let count = session.selected_roots().len();
    let (any, one) = (count > 0, count == 1);
    if button(ui, one, text::TOP, text::TOP_HINT) {
        session.send_selected_to(ListEnd::First);
    }
    if button(ui, any, text::UP, text::UP_HINT) {
        session.shift_selected(ListStep::Up);
    }
    if button(ui, any, text::DOWN, text::DOWN_HINT) {
        session.shift_selected(ListStep::Down);
    }
    if button(ui, one, text::BOTTOM, text::BOTTOM_HINT) {
        session.send_selected_to(ListEnd::Last);
    }
    if button(ui, any, text::DUPLICATE, text::DUPLICATE_HINT) {
        session.duplicate_selected();
    }
    if button(ui, any, text::DELETE, text::DELETE_HINT) {
        session.delete_selected();
    }
}

pub(super) fn order(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    if let Some(session) = screen.state.sessions.get_mut(&guid) {
        ui.horizontal_wrapped(|ui| ordering(ui, session));
    }
}

fn save(screen: &mut Screen<'_>, guid: Guid) {
    if let Err(error) = screen.state.save_profile(guid) {
        screen.fail(dialogs::SAVE_FAILED, &error);
    }
}

fn reload(screen: &mut Screen<'_>, guid: Guid) {
    if let Err(error) = screen.state.reload_items(guid) {
        screen.fail(text::OPEN_FAILED, &error);
    }
    // A backup that was read may call for the automatic copy to be offered again.
    screen.view.design.shown = None;
}

/// `LastSaveText`: "Saved" or "Auto-saved", with the day and the time of this computer.
fn last_save(screen: &mut Screen<'_>, guid: Guid) -> Option<String> {
    let saved = *screen.state.saved.get(&guid)?;
    let at = screen.backend.local_time_of(saved.at);
    let written = format_date_time(&at, "d MMM h:mm:ss tt", &screen.state.dates).ok()?;
    let how = if saved.automatic {
        text::AUTO_SAVED_AT
    } else {
        text::SAVED_AT
    };
    Some(format!("{how} {written}"))
}

pub(super) fn saving(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    let last = last_save(screen, guid);
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return;
    };
    let dirty = session.is_dirty();
    // A number still being typed counts: the press on Undo writes it first.
    let typing = number::pending_undo(ui.ctx(), guid);
    let copy = session.autosave_state();
    let (mut saves, mut reloads) = (false, false);
    ui.horizontal_wrapped(|ui| {
        let label = if dirty { text::SAVE_DIRTY } else { text::SAVE };
        saves = button(ui, true, label, text::SAVE_HINT);
        if button(ui, session.can_undo() || typing, text::UNDO, text::UNDO) {
            session.undo();
        }
        if button(ui, session.can_redo(), text::REDO, text::REDO) {
            session.redo();
        }
        reloads = button(ui, true, text::RELOAD, text::RELOAD_HINT);
        match copy {
            AutosaveState::Idle => {}
            AutosaveState::Pending => drop(ui.weak(text::AUTOSAVE_PENDING)),
            AutosaveState::Saved => drop(ui.weak(text::AUTOSAVE_SAVED)),
        }
        if let Some(last) = last {
            ui.weak(last);
        }
    });
    if saves {
        save(screen, guid);
    }
    if reloads {
        reload(screen, guid);
    }
}

/// The switches the original shows while the profile is active.
pub(super) fn switches(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    let Some(before) = screen.state.profile(&guid).filter(|p| p.active) else {
        return;
    };
    let before = before.clone();
    let mut profile: Profile = before.clone();
    ui.horizontal_wrapped(|ui| {
        let open_gl = Checkbox::new(&mut profile.open_gl, text::OPEN_GL);
        ui.add_enabled(false, open_gl)
            .on_disabled_hover_text(profiles::OPEN_GL_OFF);
        ui.checkbox(&mut profile.show_fps, text::PERFORMANCE);
        ui.checkbox(&mut profile.strict_window_matching, text::STRICT)
            .on_hover_text(profiles::STRICT_HINT);
        ui.checkbox(&mut profile.topmost, text::TOPMOST)
            .on_hover_text(profiles::TOPMOST_HINT);
        ui.checkbox(&mut profile.drag, text::DRAG)
            .on_hover_text(profiles::DRAG_HINT);
        ui.checkbox(&mut profile.resize, text::RESIZE)
            .on_hover_text(profiles::RESIZE_HINT);
    });
    if !same_value(&profile, &before) {
        screen.state.apply_profile(profile);
    }
}
