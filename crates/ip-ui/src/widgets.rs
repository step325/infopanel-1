//! The controls the pages share. Each one carries its label, so that it can be found by
//! it, also by a screen reader.

use std::fmt::Display;
use std::ops::RangeInclusive;

use eframe::egui::emath::Numeric;
use eframe::egui::{ComboBox, DragValue, Id, RichText, TextEdit, Ui};

use crate::color::{format, parse, typed};

/// The title of a group of settings.
pub(crate) fn section(ui: &mut Ui, title: &str) {
    ui.add_space(14.0);
    ui.heading(title);
    ui.separator();
}

/// The explanation under a control.
pub(crate) fn help(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).small().weak());
    ui.add_space(6.0);
}

/// A switch with its explanation.
pub(crate) fn switch(ui: &mut Ui, value: &mut bool, label: &str, explanation: &str) {
    ui.checkbox(value, label);
    help(ui, explanation);
}

/// A number field showing every decimal of its value. Only a text the user changed is
/// taken, so that a click in and out leaves the value as it is, also one outside the
/// limits. A typed number below `least` is not taken.
fn drag<N: Numeric + Display>(
    value: &mut N,
    range: RangeInclusive<N>,
    least: f64,
) -> DragValue<'_> {
    let current = value.to_string();
    DragValue::new(value)
        .range(range)
        .custom_formatter(|shown, _| N::from_f64(shown).to_string())
        .custom_parser(move |text| {
            let changed = Some(text).filter(|text| *text != current);
            changed
                .and_then(typed_number)
                .filter(|number| *number >= least)
        })
        .clamp_existing_to_range(false)
}

fn labelled(ui: &mut Ui, label: &str, field: DragValue<'_>) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        ui.add(field).labelled_by(name);
    });
}

/// A number between the limits.
pub(crate) fn number<N: Numeric + Display>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: RangeInclusive<N>,
) {
    labelled(ui, label, drag(value, range, f64::MIN));
}

/// A number that a drag changes by hundredths.
pub(crate) fn fine_number<N: Numeric + Display>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: RangeInclusive<N>,
) {
    labelled(ui, label, drag(value, range, f64::MIN).speed(0.01));
}

/// A size taken while it is typed: as the setters of the models, one of zero or less is
/// not taken and the last one stays.
pub(crate) fn size(ui: &mut Ui, label: &str, value: &mut i32, largest: i32) {
    labelled(ui, label, drag(value, 1..=largest, 1.0));
}

/// A [`size`] taken only when its box is left or with Enter, not at every digit: as a
/// `NumberBox` of `ProfilesPage.xaml`, whose binding waits for the focus to go.
pub(crate) fn size_on_leaving(ui: &mut Ui, label: &str, value: &mut i32, largest: i32) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        leave_on_press_outside(ui, ui.next_auto_id());
        let field = drag(value, 1..=largest, 1.0).update_while_editing(false);
        ui.add(field).labelled_by(name);
    });
}

/// egui takes the focus away when a click ends, and by then the click may have taken the
/// box off the screen, with what was typed. The press takes it away, while the box is
/// still there to hand that over.
fn leave_on_press_outside(ui: &Ui, id: Id) {
    let Some(shown) = ui.ctx().read_response(id) else {
        return;
    };
    let outside = ui.input(|input| {
        let at = input.pointer.interact_pos();
        input.pointer.any_pressed() && at.is_some_and(|at| !shown.rect.contains(at))
    });
    if outside {
        ui.memory_mut(|memory| memory.surrender_focus(id));
    }
}

/// A typed number, with a comma or a point before the decimals: the original reads it in
/// the language of the system.
pub(crate) fn typed_number(text: &str) -> Option<f64> {
    let plain = text.trim().replace(',', ".").replace('\u{2212}', "-");
    plain
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

/// A list to choose from. The value changes only when an entry is taken.
pub(crate) fn choice<T: PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    shown: String,
    options: impl IntoIterator<Item = (T, String)>,
) {
    ComboBox::from_label(label)
        .selected_text(shown)
        // Every entry of the longest list without scrolling.
        .height(320.0)
        .show_ui(ui, |ui| {
            for (option, text) in options {
                ui.selectable_value(value, option, text);
            }
        });
}

/// Items in rows of as many tiles of `width` as fit; `horizontal_wrapped` does not
/// wrap groups, whose width it learns only after drawing them.
pub(crate) fn tiles<T>(ui: &mut Ui, width: f32, items: &[T], mut tile: impl FnMut(&mut Ui, &T)) {
    let spacing = ui.spacing().item_spacing.x;
    let columns = ((ui.available_width() + spacing) / (width + spacing)).floor();
    for row in items.chunks((columns as usize).max(1)) {
        ui.horizontal_top(|ui| row.iter().for_each(|item| tile(ui, item)));
    }
}

/// A color as text, with a picker beside it. The text of the file is replaced only by a
/// whole color typed or picked.
pub(crate) fn color_field(ui: &mut Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let mut picked = parse(value).unwrap_or_default();
        if ui
            .color_edit_button_srgba_unmultiplied(&mut picked)
            .changed()
        {
            *value = format(picked);
        }
        // A color is taken as soon as it is whole: a click elsewhere may take the box off
        // the screen before it is seen to be left. Until then what is typed lives apart.
        let id = ui.make_persistent_id(label);
        let typing = ui.memory(|memory| memory.has_focus(id) || memory.had_focus_last_frame(id));
        let draft = ui.data_mut(|data| data.get_temp::<String>(id));
        let mut text = draft.filter(|_| typing).unwrap_or_else(|| value.clone());
        let edit = TextEdit::singleline(&mut text).id(id).desired_width(90.0);
        let edit = ui.add(edit).labelled_by(name);
        if edit.changed()
            && let Some(color) = typed(&text)
        {
            *value = color;
        }
        ui.data_mut(|data| data.insert_temp(id, text));
    });
}
