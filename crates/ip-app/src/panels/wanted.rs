//! Which panels the settings ask for, each with what builds its driver and what
//! changes while it runs (the supervisors of `Services/*PanelTask.cs`).

mod families;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use ip_frame::Rotation;
use ip_model::{DeviceBase, DisplayMask, Guid, LcdRotation, Settings, StreamSettings};
use ip_panels::PanelSettings;
use ip_ui::{PanelFamily, PanelKey};

pub(crate) use super::spec::Spec;

/// What tells two saved entries of one panel apart from two panels.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Identity {
    family: PanelFamily,
    id: String,
    /// For the identifiers several panels share.
    place: String,
}

impl Identity {
    fn new(family: PanelFamily, base: &DeviceBase) -> Self {
        let id = base.device_id.to_ascii_lowercase();
        // The C# makes these from vendor and product, or from SCSI names.
        let shared = id.starts_with(r"hid\") || id.starts_with(r"scsi\");
        let place = match shared {
            true => base.device_location.to_ascii_lowercase(),
            false => String::new(),
        };
        Self { family, id, place }
    }

    /// Whether the two, of any family, are saved entries of one device.
    pub(crate) fn same_device(&self, other: &Self) -> bool {
        self.id == other.id && self.place == other.place
    }

    /// The name of the thread of the panel.
    pub(crate) fn name(&self) -> String {
        format!("panel {:?} {} {}", self.family, self.id, self.place)
    }
}

/// What a running panel is told while it runs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Live {
    /// The profile shown; `None` if the list has none of the saved identifier.
    pub(crate) profile: Option<Guid>,
    pub(crate) settings: PanelSettings,
    pub(crate) mask: DisplayMask,
    pub(crate) flicker_fix: bool,
    pub(crate) screen_on: bool,
}

/// One saved panel.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    pub(crate) identity: Identity,
    /// As the page names it.
    pub(crate) key: PanelKey,
    pub(crate) spec: Spec,
    pub(crate) live: Live,
    /// Its own switch and that of its family are on.
    pub(crate) enabled: bool,
}

/// What the lists and their settings give to every entry.
pub(crate) struct Read<'a> {
    settings: &'a Settings,
    profiles: &'a HashSet<Guid>,
}

fn rotation(saved: &LcdRotation) -> Rotation {
    match saved {
        LcdRotation::Rotate90 => Rotation::Deg90,
        LcdRotation::Rotate180 => Rotation::Deg180,
        LcdRotation::Rotate270 => Rotation::Deg270,
        _ => Rotation::None,
    }
}

fn percent(value: i32) -> u8 {
    u8::try_from(value.clamp(0, 100)).unwrap_or(100)
}

/// The frame rate and quality of a panel: its own, or the global rate for those
/// that save none (BeadaPanel and serial Turing).
pub(crate) enum Stream<'a> {
    Own(&'a StreamSettings),
    Global,
}

impl Read<'_> {
    fn entry(
        &self,
        family: PanelFamily,
        base: &DeviceBase,
        stream: Stream<'_>,
        spec: Spec,
        switch: bool,
    ) -> Entry {
        let (fps, quality) = match stream {
            Stream::Own(stream) => (stream.target_frame_rate, stream.jpeg_quality),
            Stream::Global => (self.settings.target_frame_rate, 90),
        };
        let settings = PanelSettings {
            brightness: percent(base.brightness),
            rotation: rotation(&base.rotation),
            target_fps: u32::try_from(fps).unwrap_or(0).max(1),
            jpeg_quality: percent(quality),
        };
        let guid = base.profile_guid;
        Entry {
            identity: Identity::new(family, base),
            key: PanelKey::new(family, &base.device_id, &base.device_location),
            spec,
            live: Live {
                profile: self.profiles.contains(&guid).then_some(guid),
                settings,
                mask: DisplayMask::None,
                flicker_fix: false,
                screen_on: true,
            },
            enabled: switch && base.enabled,
        }
    }
}

/// Every saved panel of every family, in the order of the page.
pub(crate) fn entries(settings: &Settings, profiles: &HashSet<Guid>) -> Vec<Entry> {
    let read = Read { settings, profiles };
    let mut found = Vec::new();
    families::read(&read, &mut found);
    found
}
