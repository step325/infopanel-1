//! What only some families save.

use super::{DisplayMask, Options};
use crate::item::slot::Slot;

/// How often and how well the picture is sent. Every family but `BeadaPanel` saves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamSettings {
    /// Frames per second asked for.
    pub target_frame_rate: i32,
    /// Quality of the JPEG frames.
    pub jpeg_quality: i32,
}

impl StreamSettings {
    pub(super) fn new(target_frame_rate: i32, jpeg_quality: i32) -> Self {
        Self {
            target_frame_rate,
            jpeg_quality,
        }
    }
}

/// What a Thermalright panel saves besides the common properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThermalrightOptions {
    /// Frame rate and quality.
    pub stream: StreamSettings,
    /// What hides the camera hole.
    pub display_mask: DisplayMask,
    /// Crops the picture to stop some 9.16" panels from flickering.
    pub flicker_fix: bool,
}

/// What a VMAX panel saves besides the common properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmaxOptions {
    /// Whether the screen is on.
    pub screen_switch: bool,
    /// Frame rate, which the program keeps from 1 to 30, and quality.
    pub stream: StreamSettings,
}

/// `BeadaPanel` saves nothing of its own.
impl Options for () {
    const NAMES: &'static [&'static str] = &[];

    fn slot(&mut self, _name: &str) -> Option<Slot<'_>> {
        None
    }
}

impl Options for StreamSettings {
    const NAMES: &'static [&'static str] = &["TargetFrameRate", "JpegQuality"];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(Slot::Int(match name {
            "TargetFrameRate" => &mut self.target_frame_rate,
            "JpegQuality" => &mut self.jpeg_quality,
            _ => return None,
        }))
    }
}

impl Options for ThermalrightOptions {
    const NAMES: &'static [&'static str] = &[
        "TargetFrameRate",
        "JpegQuality",
        "DisplayMask",
        "FlickerFix",
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "DisplayMask" => Slot::Enum(&mut self.display_mask),
            "FlickerFix" => Slot::Bool(&mut self.flicker_fix),
            _ => return self.stream.slot(name),
        })
    }
}

impl Options for VmaxOptions {
    const NAMES: &'static [&'static str] = &["ScreenSwitch", "TargetFrameRate", "JpegQuality"];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "ScreenSwitch" => Slot::Bool(&mut self.screen_switch),
            "TargetFrameRate" => Slot::Clamped(&mut self.stream.target_frame_rate, 1, 30),
            _ => return self.stream.slot(name),
        })
    }
}
