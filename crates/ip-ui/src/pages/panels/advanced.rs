//! The advanced controls of a panel. Every slider of the original acts while dragged.

use eframe::egui::Ui;
use ip_model::{DisplayMask, PanelDevice};

use crate::PanelModelInfo;
use crate::panels::family::Family;
use crate::panels::rules;
use crate::text::panels as text;
use crate::widgets::{choice, slider, slider_stepped};

fn mask(ui: &mut Ui, value: &mut DisplayMask) {
    let shown = text::MASKS.iter().find(|(mask, _)| mask == value);
    let shown = shown.map_or_else(|| value.as_xml().to_owned(), |(_, name)| (*name).to_owned());
    let options = text::MASKS.map(|(mask, name)| (mask, name.to_owned()));
    choice(ui, text::MASK, value, shown, options);
}

pub(super) fn show<M: Family>(
    ui: &mut Ui,
    device: &mut PanelDevice<M>,
    info: Option<&PanelModelInfo>,
) {
    let model = device.model.name().to_owned();
    let brightness = &mut device.base.brightness;
    let before = *brightness;
    slider(ui, text::BRIGHTNESS, brightness, 0..=100);
    if *brightness != before {
        *brightness = (*brightness).min(rules::max_brightness(M::FAMILY));
    }
    let extras = M::extras(&mut device.options);
    if let Some(on) = extras.screen_switch {
        ui.checkbox(on, text::SCREEN_SWITCH);
    }
    if let Some(stream) = extras.stream
        && rules::streams(M::FAMILY, &model)
    {
        let rates = 1..=rules::max_frame_rate(M::FAMILY);
        slider(ui, text::TARGET_FPS, &mut stream.target_frame_rate, rates);
        if info.is_none_or(|info| info.jpeg_quality) {
            let quality = &mut stream.jpeg_quality;
            slider_stepped(ui, text::JPEG_QUALITY, quality, 50..=100, 5);
        }
    }
    if let Some(on) = extras.flicker_fix
        && rules::has_flicker_fix(&model)
    {
        ui.checkbox(on, text::FLICKER_FIX);
    }
    if let Some(value) = extras.mask
        && rules::has_display_mask(&model)
    {
        mask(ui, value);
    }
}
