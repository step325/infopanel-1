//! The elements of `settings.xml`, and where each is stored.

use super::{
    EditorSettings, InterfaceSettings, MultiDeviceModes, PanelDevices, SensorSettings, Settings,
    StopwatchHotkeys, WebServerSettings,
};
use crate::item::properties::{Layout, Properties};
use crate::item::slot::Slot;

impl Properties for Settings {
    // The properties written by hand in C# (the lists) first, then the generated ones.
    const NAMES: &'static [&'static [&'static str]] = &[
        PanelDevices::NAMES,
        &["HotkeyBindings"],
        InterfaceSettings::NAMES,
        EditorSettings::LOOK,
        SensorSettings::NAMES,
        MultiDeviceModes::NAMES,
        StopwatchHotkeys::NAMES,
        WebServerSettings::NAMES,
        &["TargetFrameRate", "TargetGraphUpdateRate", "Version"],
        EditorSettings::AUTOSAVE,
        &["ProgramSpecificPanelsEnabled"],
        &["HideOtherProfilesWhenProgramSpecificShown"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        self.ui
            .slot(name)
            .or_else(|| self.devices.slot(name))
            .or_else(|| self.editor.slot(name))
            .or_else(|| self.sensors.slot(name))
            .or_else(|| self.multi_device.slot(name))
            .or_else(|| self.stopwatch.slot(name))
            .or_else(|| self.web_server.slot(name))
            .or_else(|| {
                Some(match name {
                    "HotkeyBindings" => Slot::Field(&mut self.hotkey_bindings),
                    "TargetFrameRate" => Slot::Int(&mut self.target_frame_rate),
                    "TargetGraphUpdateRate" => Slot::Int(&mut self.target_graph_update_rate),
                    "Version" => Slot::Int(&mut self.version),
                    "ProgramSpecificPanelsEnabled" => {
                        Slot::Bool(&mut self.program_specific_panels_enabled)
                    }
                    "HideOtherProfilesWhenProgramSpecificShown" => {
                        Slot::Bool(&mut self.hide_other_profiles_when_program_specific_shown)
                    }
                    _ => return None,
                })
            })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
