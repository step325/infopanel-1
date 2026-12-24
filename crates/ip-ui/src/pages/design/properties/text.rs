//! The properties of the text family (`TextProperties.xaml`), with its limits.

use eframe::egui::Ui;
use ip_model::{DisplayItem, TextStyle};

use crate::dialog::Dialog;
use crate::pages::Screen;
use crate::pages::design::properties::font;
use crate::text::properties as text;
use crate::widgets::{choice, color_field, number};

/// The blend modes the original offers for the glow (`TextProperties.xaml.cs:44-52`).
const BLEND_MODES: [&str; 6] = [
    "SrcOver",
    "Screen",
    "Plus",
    "Overlay",
    "SoftLight",
    "HardLight",
];

fn name_field(ui: &mut Ui, item: &mut DisplayItem) {
    let Some(base) = ip_editor::base_mut(item) else {
        return;
    };
    ui.horizontal(|ui| {
        let label = ui.label(text::TEXT).id;
        ui.text_edit_singleline(&mut base.name).labelled_by(label);
    });
}

fn switches(ui: &mut Ui, style: &mut TextStyle) {
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut style.underline, text::UNDERLINE);
        ui.checkbox(&mut style.strikeout, text::STRIKEOUT);
        ui.checkbox(&mut style.right_align, text::RIGHT_ALIGN);
        ui.checkbox(&mut style.uppercase, text::UPPERCASE);
        for (value, label) in [
            (&mut style.wrap, text::WRAP),
            (&mut style.ellipsis, text::ELLIPSIS),
            (&mut style.center_align, text::CENTER_ALIGN),
            (&mut style.marquee, text::MARQUEE),
        ] {
            ui.checkbox(value, label).on_hover_text(text::NEEDS_WIDTH);
        }
    });
}

fn sizes(ui: &mut Ui, style: &mut TextStyle) {
    number(ui, text::FIXED_WIDTH, &mut style.width, 0..=i32::MAX);
    if style.marquee {
        let spacing = &mut style.marquee_spacing;
        number(ui, text::MARQUEE_SPACING, spacing, 0..=i32::MAX);
        number(ui, text::MARQUEE_SPEED, &mut style.marquee_speed, 1..=1000);
    }
    color_field(ui, text::COLOR, &mut style.color);
    number(ui, text::SIZE, &mut style.font_size, 1..=i32::MAX);
}

fn glow(ui: &mut Ui, screen: &mut Screen<'_>, style: &mut TextStyle) {
    let switched = ui.checkbox(&mut style.glow_enabled, text::GLOW).changed();
    if switched && style.glow_enabled && !screen.view.design.glow_silenced {
        screen.view.dialog = Some(Dialog::Glow(false));
    }
    if !style.glow_enabled {
        return;
    }
    color_field(ui, text::GLOW_COLOR, &mut style.glow_color);
    let shown = style.glow_blend_mode.clone();
    let modes = BLEND_MODES.map(|mode| (mode.to_owned(), mode.to_owned()));
    choice(
        ui,
        text::GLOW_BLEND,
        &mut style.glow_blend_mode,
        shown,
        modes,
    );
    number(ui, text::GLOW_RADIUS, &mut style.glow_radius, 2..=20);
    ui.weak("?").on_hover_text(text::GLOW_TIPS);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, item: &mut DisplayItem) {
    name_field(ui, item);
    if let Some(style) = item.style_mut() {
        switches(ui, style);
        font::show(ui, screen, style);
        sizes(ui, style);
        glow(ui, screen, style);
    }
    if let Some(base) = ip_editor::base_mut(item) {
        number(ui, text::ROTATION, &mut base.rotation, -180..=180);
    }
}
