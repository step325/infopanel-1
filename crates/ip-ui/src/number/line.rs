//! A line of text that reaches the model when the box is left, as a `TextBox` of the
//! original bound to a property ("tab to apply"): what is typed waits in the drafts of the
//! numbers, which also take it when a click removes the box from the screen.

use eframe::egui::{TextEdit, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid};

use super::{Rule, Target, draft};

/// A text box with its label, showing `value` of the item of `at`; `set` writes what was
/// typed in it, and may refuse it.
pub(crate) fn line(
    ui: &mut Ui,
    label: &str,
    value: &str,
    at: (Guid, ItemId),
    set: fn(&mut DisplayItem, &str),
) {
    line_to(ui, label, value, Target::Line(at.0, at.1, set));
}

/// A [`line`] whose text goes to `target`.
pub(crate) fn line_to(ui: &mut Ui, label: &str, value: &str, target: Target) {
    let name = ui.label(label).id;
    // With its owner, as the numeric fields: the box must not bring its text to another.
    let id = ui.make_persistent_id((label, target.owner()));
    let held = draft::held(ui.ctx(), id);
    let mut text = held.clone().unwrap_or_else(|| value.to_owned());
    let edit = TextEdit::singleline(&mut text).id(id).desired_width(260.0);
    let edit = ui.add(edit).labelled_by(name);
    if held.is_some() || edit.changed() {
        let typed = draft::Typed {
            text,
            value: 0.0,
            changed: edit.changed(),
            stepped: false,
            area: edit.rect,
        };
        // A rule that never follows the typing.
        draft::keep(ui, id, typed, (Rule::whole(0, 0), target));
    }
}
