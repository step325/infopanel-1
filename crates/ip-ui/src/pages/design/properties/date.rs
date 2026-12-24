//! The format of a clock or a calendar (`DateTimeProperties.xaml`): ready ones, parts
//! to insert and a preview of the time of now.

use std::time::Duration;

use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{ComboBox, Id, TextEdit, Ui};
use ip_dotnet::format_date_time;

use crate::pages::Screen;
use crate::text::properties as text;

/// The box of the format, and where its caret is.
fn format_field(ui: &mut Ui, format: &mut String) -> Id {
    ui.horizontal(|ui| {
        let name = ui.label(text::FORMAT).id;
        ui.add(TextEdit::singleline(format).desired_width(200.0))
            .labelled_by(name)
            .id
    })
    .inner
}

fn templates(ui: &mut Ui, format: &mut String, clock: bool) {
    let ready: &[(&str, &str)] = if clock {
        &text::CLOCK_TEMPLATES
    } else {
        &text::CALENDAR_TEMPLATES
    };
    let shown = ready.iter().find(|(_, pattern)| pattern == format);
    ComboBox::from_label(text::TEMPLATES)
        .selected_text(shown.map_or(text::CUSTOM, |(name, _)| name))
        .show_ui(ui, |ui| {
            for (name, pattern) in ready {
                let selected = pattern == format;
                if ui.selectable_label(selected, *name).clicked() {
                    (*pattern).clone_into(format);
                }
            }
        });
}

/// Puts `part` where the caret of the box was, or at the end.
fn insert(ui: &Ui, field: Id, format: &mut String, part: &str) {
    let state = TextEdit::load_state(ui.ctx(), field);
    let length = format.chars().count();
    let caret = state.as_ref().and_then(|state| state.cursor.char_range());
    let at = caret.map_or(length, |range| range.primary.index.0.min(length));
    let byte = format.char_indices().nth(at).map_or(format.len(), |c| c.0);
    format.insert_str(byte, part);
    if let Some(mut state) = state {
        let after = CCursor::new(at + part.chars().count());
        state.cursor.set_char_range(Some(CCursorRange::one(after)));
        state.store(ui.ctx(), field);
    }
}

fn builder(ui: &mut Ui, field: Id, format: &mut String, clock: bool) {
    ui.weak(text::BUILDER);
    let parts: &[(&str, &str)] = if clock {
        &text::TIME_PARTS
    } else {
        &text::DATE_PARTS
    };
    ui.horizontal_wrapped(|ui| {
        for (part, hint) in parts {
            if ui.button(*part).on_hover_text(*hint).clicked() {
                insert(ui, field, format, part);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (label, part, hint) in text::SEPARATORS {
            if ui.button(label).on_hover_text(hint).clicked() {
                insert(ui, field, format, part);
            }
        }
    });
}

fn preview(ui: &mut Ui, screen: &mut Screen<'_>, format: &str) {
    ui.weak(text::PREVIEW);
    let now = screen.backend.local_time();
    match format_date_time(&now, format, &screen.state.dates) {
        Ok(shown) => ui.label(shown),
        Err(_) => ui.colored_label(ui.visuals().error_fg_color, text::INVALID_FORMAT),
    };
    ui.ctx().request_repaint_after(Duration::from_secs(1));
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, format: &mut String, clock: bool) {
    let field = format_field(ui, format);
    templates(ui, format, clock);
    preview(ui, screen, format);
    builder(ui, field, format, clock);
}
