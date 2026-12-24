//! The elements of a profile.

use super::Profile;
use crate::item::properties::{Layout, Properties};
use crate::item::slot::Slot;
use crate::listed::Tagged;

impl Tagged for Profile {
    const TAG: &'static str = "Profile";
}

impl Properties for Profile {
    // The properties written by hand in C# first, then the generated ones.
    const NAMES: &'static [&'static [&'static str]] = &[
        &["Guid", "Name", "Width", "Height", "Drag", "BackgroundColor"],
        &["Active", "Topmost", "Font", "FontSize", "Color"],
        &["WindowX", "WindowY", "TargetWindow", "Resize"],
        &["StrictWindowMatching", "TriggerProcessNames"],
        &["IsSelected", "ShowFps", "OpenGL", "FontScale"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Guid" => Slot::Field(&mut self.guid),
            "Name" => Slot::Text(&mut self.name),
            "Width" => Slot::Positive(&mut self.width),
            "Height" => Slot::Positive(&mut self.height),
            "Drag" => Slot::Bool(&mut self.drag),
            "BackgroundColor" => Slot::Text(&mut self.background_color),
            "Active" => Slot::Bool(&mut self.active),
            "Topmost" => Slot::Bool(&mut self.topmost),
            "Font" => Slot::Text(&mut self.font),
            "FontSize" => Slot::Positive(&mut self.font_size),
            "Color" => Slot::Text(&mut self.color),
            "WindowX" => Slot::Int(&mut self.window_x),
            "WindowY" => Slot::Int(&mut self.window_y),
            "TargetWindow" => Slot::Field(&mut self.target_window),
            "Resize" => Slot::Bool(&mut self.resize),
            "StrictWindowMatching" => Slot::Bool(&mut self.strict_window_matching),
            "TriggerProcessNames" => Slot::OptionalText(&mut self.trigger_process_names),
            "IsSelected" => Slot::Bool(&mut self.is_selected),
            "ShowFps" => Slot::Bool(&mut self.show_fps),
            "OpenGL" => Slot::Bool(&mut self.open_gl),
            "FontScale" => Slot::Field(&mut self.font_scale),
            _ => return None,
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
