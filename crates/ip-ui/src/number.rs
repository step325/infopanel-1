//! The one numeric field of the interface, as the `NumberBox` of the original: a text box
//! with two buttons, whose text reaches the model when the box is left, or, for the fields
//! of [`Rule::while_typing`], as it is typed. What is typed waits in a draft (see
//! [`draft`]); the steps apply it and add to it.

mod apply;
mod draft;
mod rule;
mod steps;

use eframe::egui::accesskit::Role;
use eframe::egui::{TextEdit, Ui};

pub(crate) use apply::{after_drawing, before_drawing, commit_all};
pub(crate) use draft::{Target, pending_undo};
pub(crate) use rule::Rule;

/// A numeric field with its label, showing `value`. What the user puts in it is written
/// to `target` by [`before_drawing`] or [`after_drawing`], never by the field itself.
pub(crate) fn field(ui: &mut Ui, label: &str, rule: Rule, value: f64, target: Target) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        // With its owner: the box remembers what it held, and must not bring it to another.
        let id = ui.make_persistent_id((label, target.owner()));
        let focused = ui.is_enabled() && ui.memory(|memory| memory.has_focus(id));
        let typed_step = if focused {
            steps::keyed(ui, &rule)
        } else {
            0.0
        };
        let held = draft::held(ui.ctx(), id);
        let mut text = held.clone().unwrap_or_else(|| rule.shown(value));
        let step_from = |text: &str, typed: bool, delta: f64| {
            let from = typed.then(|| rule.accept(text)).flatten();
            rule.shown(rule.stepped(from.unwrap_or(value), delta))
        };
        if typed_step != 0.0 {
            text = step_from(&text, held.is_some(), typed_step);
        }
        let edit = TextEdit::singleline(&mut text).id(id).desired_width(70.0);
        let edit = ui.add(edit).labelled_by(name);
        ui.ctx()
            .accesskit_node_builder(edit.id, |node| node.set_role(Role::SpinButton));
        let clicked = steps::buttons(ui, label, &rule);
        if clicked != 0.0 {
            let typed = held.is_some() || edit.changed() || typed_step != 0.0;
            text = step_from(&text, typed, clicked);
        }
        let stepped = typed_step != 0.0 || clicked != 0.0;
        let changed = edit.changed() || stepped;
        if held.is_some() || changed {
            let typed = draft::Typed {
                text,
                value,
                changed,
                stepped,
            };
            draft::keep(ui, &edit, typed, (rule, target));
        }
    });
}
