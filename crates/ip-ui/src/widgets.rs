//! The controls the pages share. Each one carries its label, so that it can be found by
//! it, also by a screen reader.

use std::ops::RangeInclusive;

use eframe::egui::emath::Numeric;
use eframe::egui::{ComboBox, DragValue, RichText, TextEdit, Ui};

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

/// A number. One outside the limits is left as it is until the user edits it.
pub(crate) fn number<N: Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: RangeInclusive<N>,
) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let drag = DragValue::new(value)
            .range(range)
            .custom_parser(typed_number)
            .clamp_existing_to_range(false);
        ui.add(drag).labelled_by(name);
    });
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

/// A text box whose value changes only when it is left.
pub(crate) fn lazy_text(ui: &mut Ui, label: &str, value: &mut String) {
    let name = ui.label(label).id;
    let id = ui.make_persistent_id(label);
    let draft = ui.data_mut(|data| data.get_temp::<String>(id));
    let mut text = draft.unwrap_or_else(|| value.clone());
    let edit = ui.add(TextEdit::singleline(&mut text).desired_width(220.0));
    let edit = edit.labelled_by(name);
    if edit.lost_focus() {
        value.clone_from(&text);
    }
    // Asked before the lock of `data_mut`, which `has_focus` takes too.
    let typing = edit.has_focus();
    ui.data_mut(|data| {
        if typing {
            data.insert_temp(id, text);
        } else {
            data.remove::<String>(id);
        }
    });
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
        // What is being typed lives apart until the box is left.
        let id = ui.make_persistent_id(label);
        let draft = ui.data_mut(|data| data.get_temp::<String>(id));
        let mut text = draft.unwrap_or_else(|| value.clone());
        let edit = ui.add(TextEdit::singleline(&mut text).desired_width(90.0));
        let edit = edit.labelled_by(name);
        if edit.lost_focus()
            && text != *value
            && let Some(color) = typed(&text)
        {
            *value = color;
        }
        // Asked before the lock of `data_mut`, which `has_focus` takes too.
        let typing = edit.has_focus();
        ui.data_mut(|data| {
            if typing {
                data.insert_temp(id, text);
            } else {
                data.remove::<String>(id);
            }
        });
    });
}
