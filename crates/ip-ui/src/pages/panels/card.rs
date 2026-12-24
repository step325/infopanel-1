//! One saved panel: what it is, how it is doing and what the user chooses for it.

use eframe::egui::{CollapsingHeader, Color32, Ui};
use ip_model::PanelDevice;

use super::advanced;
use crate::pages::Screen;
use crate::panels::family::Family;
use crate::text::panels as text;
use crate::widgets::choice;
use crate::{PanelKey, PanelModelInfo, PanelStatus};

fn status_line<M: Family>(ui: &mut Ui, status: &PanelStatus) {
    if status.running {
        let line = text::running(status.frames_per_second, status.frame_time_ms);
        ui.colored_label(Color32::from_rgb(46, 139, 87), line);
        return;
    }
    if let Some(line) = text::not_running(M::FAMILY) {
        ui.colored_label(Color32::ORANGE, line);
    }
    if let Some(problem) = &status.problem {
        ui.colored_label(Color32::ORANGE, problem.to_string());
    }
}

/// Which profile the panel shows, and how it is turned.
fn selectors<M: Family>(ui: &mut Ui, screen: &Screen<'_>, device: &mut PanelDevice<M>) {
    let current = device.base.profile_guid;
    let shown = screen.state.profile(&current);
    let shown = shown.map_or_else(String::new, |profile| profile.name.clone());
    let options = screen.state.known_profiles();
    let options = options.map(|profile| (profile.guid, profile.name.clone()));
    choice(
        ui,
        text::PROFILE,
        &mut device.base.profile_guid,
        shown,
        options,
    );
    let rotation = &mut device.base.rotation;
    let shown = text::ROTATIONS.iter().find(|(value, _)| value == rotation);
    let shown = shown.map_or_else(
        || rotation.as_xml().to_owned(),
        |(_, name)| (*name).to_owned(),
    );
    let options = text::ROTATIONS.map(|(value, name)| (value, name.to_owned()));
    choice(ui, text::ROTATION, rotation, shown, options);
}

fn facts<M: Family>(
    ui: &mut Ui,
    screen: &Screen<'_>,
    device: &PanelDevice<M>,
) -> Option<PanelModelInfo> {
    let base = &device.base;
    let model = device.model.name();
    let info = screen
        .backend
        .panel_model(M::FAMILY, &base.device_id, model);
    let key = PanelKey::new(M::FAMILY, &base.device_id, &base.device_location);
    let status = screen.state.panels.status.get(&key).cloned();
    let status = status.unwrap_or_default();
    let name = info.as_ref().map_or(model, |info| info.name.as_str());
    let title = ui.strong(super::shown_name(M::FAMILY, name));
    if let Some(details) = &status.details {
        title.on_hover_text(details);
    }
    ui.label(text::place(&base.device_id, &base.device_location));
    if let Some(info) = &info {
        let mut size = text::dimensions(M::FAMILY, info.width, info.height);
        if let Some(firmware) = &status.firmware {
            size = text::with_firmware(&size, firmware);
        }
        ui.label(size);
    }
    if base.enabled {
        status_line::<M>(ui, &status);
    }
    info
}

/// The card of a device; true if the user removes it.
pub(super) fn show<M: Family>(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    device: &mut PanelDevice<M>,
) -> bool {
    ui.group(|ui| {
        let info = facts(ui, screen, device);
        selectors(ui, screen, device);
        ui.checkbox(&mut device.base.enabled, text::ENABLED);
        let removed = ui.button(text::REMOVE).clicked();
        CollapsingHeader::new(text::ADVANCED).show(ui, |ui| {
            advanced::show(ui, device, info.as_ref());
        });
        removed
    })
    .inner
}
