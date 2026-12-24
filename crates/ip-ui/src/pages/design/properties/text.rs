//! The properties of the text family (`TextProperties.xaml`), with its limits.

use eframe::egui::Ui;
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, TextStyle};

use crate::dialog::Dialog;
use crate::number::{Rule, Target, field};
use crate::pages::Screen;
use crate::pages::design::properties::font;
use crate::text::properties as text;
use crate::widgets::{choice, color_field};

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
        let (rule, speed) = (Rule::whole(1, 1000), style.marquee_speed);
        styled(ui, at, text::MARQUEE_SPEED, rule, speed, |item, v| {
            item.style_mut()
                .into_iter()
                .for_each(|s| s.marquee_speed = v as i32);
        });
    }
    color_field(ui, text::COLOR, &mut style.color);
    let (rule, size) = (Rule::size(i32::MAX), style.font_size);
    styled(ui, at, text::SIZE, rule, size, |item, v| {
        item.style_mut()
            .into_iter()
            .for_each(|s| s.font_size = v as i32);
    });
}

fn glow(ui: &mut Ui, screen: &mut Screen<'_>, at: At, style: &mut TextStyle) {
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
    let (rule, radius) = (Rule::whole(2, 20), style.glow_radius);
    styled(ui, at, text::GLOW_RADIUS, rule, radius, |item, v| {
        item.style_mut()
            .into_iter()
            .for_each(|s| s.glow_radius = v as i32);
    });
    ui.weak("?").on_hover_text(text::GLOW_TIPS);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    name_field(ui, item);
    if let Some(style) = item.style_mut() {
        switches(ui, style);
        font::show(ui, screen, style);
        sizes(ui, at, style);
        glow(ui, screen, at, style);
    }
    if let Some(base) = item.base() {
        let turn = Target::Item(at.0, at.1, |item, v| {
            ip_editor::base_mut(item)
                .into_iter()
                .for_each(|base| base.rotation = v as i32);
        });
        let rule = Rule::whole(-180, 180);
        field(ui, text::ROTATION, rule, base.rotation.into(), turn);
    }
}
