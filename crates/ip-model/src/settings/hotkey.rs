//! Hotkeys. Keys and modifiers are the texts of the file: see [`crate::Key`] and
//! [`crate::Modifiers`] for their meaning.

use ip_dotnet::xml::Guid;

use crate::item::properties::{Layout, Properties};
use crate::item::slot::Slot;
use crate::listed::Tagged;
use crate::{Key, Modifiers};

const NONE: &str = "None";

/// Gives the texts of a hotkey the spelling .NET writes; one that is not understood
/// stays as it is.
fn respell(modifiers: &mut String, key: &mut String) {
    if let Some(read) = Modifiers::from_xml(modifiers) {
        *modifiers = read.to_xml();
    }
    if let Some(read) = Key::from_xml(key) {
        read.name().clone_into(key);
    }
}

/// A key with its modifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Names of `ModifierKeys`.
    pub modifiers: String,
    /// Name of a `Key`; `None` disables the shortcut.
    pub key: String,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            modifiers: NONE.to_owned(),
            key: NONE.to_owned(),
        }
    }
}

/// The hotkeys of the bundled stopwatch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StopwatchHotkeys {
    /// Starts it.
    pub start: Shortcut,
    /// Stops it.
    pub stop: Shortcut,
    /// Sets it back to zero.
    pub reset: Shortcut,
}

impl StopwatchHotkeys {
    pub(super) const NAMES: &'static [&'static str] = &[
        "StopwatchHotkeyStartModifiers",
        "StopwatchHotkeyStartKey",
        "StopwatchHotkeyStopModifiers",
        "StopwatchHotkeyStopKey",
        "StopwatchHotkeyResetModifiers",
        "StopwatchHotkeyResetKey",
    ];

    pub(super) fn normalize(&mut self) {
        for shortcut in [&mut self.start, &mut self.stop, &mut self.reset] {
            respell(&mut shortcut.modifiers, &mut shortcut.key);
        }
    }

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(Slot::Text(match name {
            "StopwatchHotkeyStartModifiers" => &mut self.start.modifiers,
            "StopwatchHotkeyStartKey" => &mut self.start.key,
            "StopwatchHotkeyStopModifiers" => &mut self.stop.modifiers,
            "StopwatchHotkeyStopKey" => &mut self.stop.key,
            "StopwatchHotkeyResetModifiers" => &mut self.reset.modifiers,
            "StopwatchHotkeyResetKey" => &mut self.reset.key,
            _ => return None,
        }))
    }
}

/// `HotkeyBinding`: a hotkey that shows a profile on a panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotkeyBinding {
    /// Names of `ModifierKeys`.
    pub modifier_keys: String,
    /// Name of a `Key`.
    pub key: String,
    /// Family of the panel: `Beada`, `Turing`, `LianLi`, `Thermalright` or `Vmax`.
    pub device_type: String,
    /// Identifier of the panel.
    pub device_id: String,
    /// Where it is plugged in.
    pub device_location: String,
    /// The profile to show.
    pub profile_guid: Guid,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for HotkeyBinding {
    fn default() -> Self {
        Self {
            modifier_keys: NONE.to_owned(),
            key: NONE.to_owned(),
            device_type: String::new(),
            device_id: String::new(),
            device_location: String::new(),
            profile_guid: Guid::default(),
            layout: Layout::default(),
        }
    }
}

impl HotkeyBinding {
    pub(super) fn normalize(&mut self) {
        respell(&mut self.modifier_keys, &mut self.key);
    }
}

impl Tagged for HotkeyBinding {
    const TAG: &'static str = "HotkeyBinding";
}

impl Properties for HotkeyBinding {
    const NAMES: &'static [&'static [&'static str]] = &[
        &["ModifierKeys", "Key", "DeviceType", "DeviceId"],
        &["DeviceLocation", "ProfileGuid"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "ModifierKeys" => Slot::Text(&mut self.modifier_keys),
            "Key" => Slot::Text(&mut self.key),
            "DeviceType" => Slot::Text(&mut self.device_type),
            "DeviceId" => Slot::Text(&mut self.device_id),
            "DeviceLocation" => Slot::Text(&mut self.device_location),
            "ProfileGuid" => Slot::Field(&mut self.profile_guid),
            _ => return None,
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
