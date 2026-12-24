//! The controls the pages share. Each one carries its label, so that it can be found by
//! it, also by a screen reader.

use std::ops::RangeInclusive;

use eframe::egui::{ComboBox, RichText, Slider, SliderClamping, TextEdit, Ui};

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

/// A list of the names of an enum of a file, shown as the file writes them.
pub(crate) fn named<T: PartialEq + Clone>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    options: &[T],
    name: fn(&T) -> &str,
) {
    let shown = name(value).to_owned();
    let entry = |option: &T| (option.clone(), name(option).to_owned());
    choice(ui, label, value, shown, options.iter().map(entry));
}

/// A slider of the original with its number beside it, which acts while it is dragged.
/// A value outside it stays until the slider is moved.
pub(crate) fn slider(ui: &mut Ui, label: &str, value: &mut i32, range: RangeInclusive<i32>) {
    slider_stepped(ui, label, value, range, 1);
}

/// A [`slider`] whose values are `step` apart, as its `TickFrequency`.
pub(crate) fn slider_stepped(
    ui: &mut Ui,
    label: &str,
    value: &mut i32,
    range: RangeInclusive<i32>,
    step: i32,
) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let slider = Slider::new(value, range)
            .show_value(false)
            .step_by(step.into())
            .clamping(SliderClamping::Edits);
        ui.add(slider).labelled_by(name);
        ui.label(value.to_string());
    });
}

/// A line of text that follows the typing, such as a name; `limit` is its `MaxLength`,
/// which does not cut what a file holds.
pub(crate) fn text_box(ui: &mut Ui, label: &str, value: &mut String, limit: usize) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let edit = TextEdit::singleline(value).char_limit(limit);
        ui.add(edit).labelled_by(name);
    });
}

/// A box that can only be read, as a `TextBox` with `IsReadOnly`.
pub(crate) fn read_only(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let mut shown = value;
        let edit = TextEdit::singleline(&mut shown).desired_width(260.0);
        ui.add(edit).labelled_by(name);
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
