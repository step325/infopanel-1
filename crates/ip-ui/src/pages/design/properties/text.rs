//! The properties of the text family (`TextProperties.xaml`), with its limits.

use eframe::egui::Ui;
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, TextStyle};

use crate::dialog::Dialog;
use crate::number::{Rule, Target, field};
use crate::pages::Screen;
use crate::pages::design::properties::font;
use crate::text::properties as text;
use crate::widgets::{choice, color_field, slider, text_box};

/// The blend modes the original offers for the glow (`TextProperties.xaml.cs:44-52`).
const BLEND_MODES: [&str; 6] = [
    "SrcOver",
    "Screen",
    "Plus",
    "Overlay",
    "SoftLight",
    "HardLight",
];

type At = (Guid, ItemId);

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

/// A number of the style of the item of `at`.
fn styled(
    ui: &mut Ui,
    at: At,
    label: &str,
    rule: Rule,
    value: i32,
    set: fn(&mut DisplayItem, f64),
) {
    let target = Target::Item(at.0, at.1, set);
    field(ui, label, rule, value.into(), target);
}

fn sizes(ui: &mut Ui, at: At, style: &mut TextStyle) {
    let any = Rule::whole(0, i32::MAX);
    styled(ui, at, text::FIXED_WIDTH, any, style.width, |item, v| {
        item.style_mut()
            .into_iter()
            .for_each(|s| s.width = v as i32);
    });
    if style.marquee {
        let spacing = style.marquee_spacing;
        styled(ui, at, text::MARQUEE_SPACING, any, spacing, |item, v| {
            item.style_mut()
                .into_iter()
                .for_each(|s| s.marquee_spacing = v as i32);
        });
        slider(ui, text::MARQUEE_SPEED, &mut style.marquee_speed, 1..=1000);
    }
    color_field(ui, text::COLOR, &mut style.color);
    let (rule, size) = (Rule::size(i32::MAX).while_typing(), style.font_size);
    styled(ui, at, text::SIZE, rule, size, |item, v| {
        item.style_mut()
            .into_iter()
            .for_each(|s| s.font_size = v as i32);
    });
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
    slider(ui, text::GLOW_RADIUS, &mut style.glow_radius, 2..=20);
    ui.weak("?").on_hover_text(text::GLOW_TIPS);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    if let Some(base) = ip_editor::base_mut(item) {
        text_box(ui, text::TEXT, &mut base.name, usize::MAX);
    }
    if let Some(style) = item.style_mut() {
        switches(ui, style);
        font::show(ui, screen, style);
        sizes(ui, at, style);
        glow(ui, screen, style);
    }
    if let Some(base) = ip_editor::base_mut(item) {
        slider(ui, text::ROTATION, &mut base.rotation, -180..=180);
    }
}
