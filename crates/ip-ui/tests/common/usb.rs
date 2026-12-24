//! USB panels as the program hands them over, and the sliders of their page.

use eframe::egui::{accesskit::Role, pos2};
use egui_kittest::kittest::Queryable;
use ip_model::{Listed, PanelDevice, PanelDevices, PanelModel};
use ip_ui::{AppState, FoundPanel, Page};

use super::{Fake, TempDir, Ui, click, on_page, state};

/// A saved device of a family, at a place.
pub fn device<M: PanelModel>(model: M, id: &str, location: &str) -> Listed<PanelDevice<M>> {
    let mut device = M::new_device();
    device.model = model;
    device.base.device_id = id.to_owned();
    device.base.device_location = location.to_owned();
    Listed::Known(device)
}

pub fn found(id: &str, location: &str, model: &str) -> FoundPanel {
    FoundPanel {
        device_id: id.to_owned(),
        location: location.to_owned(),
        model: model.to_owned(),
        ..FoundPanel::default()
    }
}

/// The page of the panels, its families switched on as `setup` says.
pub fn panels_page(dir: &TempDir, setup: impl FnOnce(&mut AppState)) -> Ui {
    let mut state = state(dir, &["One", "Two"]);
    setup(&mut state);
    on_page(state, Page::UsbPanels, Fake::default())
}

pub fn devices(ui: &Ui) -> &PanelDevices {
    &ui.state().state().settings.devices
}

/// Opens the advanced controls of the only panel shown.
pub fn advanced(ui: &mut Ui) {
    click(ui, "Advanced");
}

pub fn has_slider(ui: &Ui, label: &str) -> bool {
    ui.query_by_role_and_label(Role::Slider, label).is_some()
}

/// Drags a slider by `x` from its middle and lets go.
pub fn slide(ui: &mut Ui, label: &str, x: f32) {
    let rect = ui.get_by_role_and_label(Role::Slider, label).rect();
    ui.drag_at(rect.center());
    ui.run();
    let end = pos2(rect.center().x + x, rect.center().y);
    ui.hover_at(end);
    ui.run();
    ui.drop_at(end);
    ui.run();
}
