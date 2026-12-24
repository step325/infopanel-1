//! The USB panels as the interface shows them: what the program says of each and what a
//! search found.

use std::collections::{HashMap, HashSet};

use crate::text::panels as text;

/// One of the eight families of USB panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PanelFamily {
    /// `BeadaPanel`.
    Beada,
    /// Turzx, serial and USB.
    Turing,
    /// Lian Li.
    LianLi,
    /// Thermalright.
    Thermalright,
    /// Thermaltake and `ASRock`.
    Thermaltake,
    /// Jungle Leopard and Hongtai.
    Jl,
    /// Jonsbo.
    Jonsbo,
    /// VMAX.
    Vmax,
}

/// The panel a status is about, as `settings.xml` names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PanelKey {
    /// Its family.
    pub family: PanelFamily,
    /// `DeviceId`.
    pub device_id: String,
    /// `DeviceLocation`.
    pub location: String,
}

impl PanelKey {
    /// The key of a saved device.
    pub fn new(family: PanelFamily, device_id: &str, location: &str) -> Self {
        Self {
            family,
            device_id: device_id.to_owned(),
            location: location.to_owned(),
        }
    }
}

/// What the program knows of the model of a panel (the model tables of the drivers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelModelInfo {
    /// Name shown.
    pub name: String,
    /// Width of its pictures.
    pub width: u32,
    /// Height of its pictures.
    pub height: u32,
    /// Whether it is fed with JPEG, whose quality can be chosen.
    pub jpeg_quality: bool,
}

/// Why a panel is not running.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PanelProblem {
    /// No connected device is the panel.
    #[error("{}", text::NOT_FOUND)]
    NotFound,
    /// Several could be it.
    #[error("{}", text::AMBIGUOUS)]
    Ambiguous,
    /// Held by another session.
    #[error("{}", text::BUSY)]
    Busy,
    /// The saved bridge is behind a panel of another family.
    #[error("{}", text::OTHER_FAMILY)]
    OtherFamily,
    /// Its video interface is missing.
    #[error("{}", text::NO_VIDEO)]
    NoVideoInterface,
    /// A message was cut short: the panel still waits for its end.
    #[error("{}", text::UNFINISHED)]
    Unfinished,
    /// Anything else, as the program words it.
    #[error("{0}")]
    Other(String),
}

/// How a panel is doing, told by the program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PanelStatus {
    /// It is taking pictures.
    pub running: bool,
    /// Frames per second.
    pub frames_per_second: u32,
    /// Mean time of a frame, in milliseconds.
    pub frame_time_ms: u64,
    /// Firmware version, for the panels that tell it (`BeadaPanel`, Jungle Leopard).
    pub firmware: Option<String>,
    /// What the panel said of itself, shown when the pointer is on its name (the
    /// ChiZhu Thermalright).
    pub details: Option<String>,
    /// Why it is not running.
    pub problem: Option<PanelProblem>,
}

/// One panel a search found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoundPanel {
    /// What to save as `DeviceId`.
    pub device_id: String,
    /// Where it is plugged in.
    pub location: String,
    /// The name of its model, as the settings file writes it.
    pub model: String,
    /// Every name it may have been saved by, for the panels behind an MS9132 bridge
    /// (`Ms9132Found::is`); empty for the others.
    pub names: Vec<String>,
    /// Serial number, which alone names a `BeadaPanel`.
    pub serial: String,
    /// The frame rate its model starts with, for the families that have one.
    pub frame_rate: Option<i32>,
    /// The driver Windows gives it, when it is the wrong one.
    pub driver_issue: Option<String>,
}

/// A saved panel that several found ones answer to: the user says which it drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PanelChoice {
    pub family: PanelFamily,
    pub saved_id: String,
    pub saved_location: String,
    pub candidates: Vec<FoundPanel>,
}

/// The panels, beyond what the settings hold.
#[derive(Debug, Clone, Default)]
pub struct Panels {
    /// The state of each panel, filled by the program.
    pub status: HashMap<PanelKey, PanelStatus>,
    pub(crate) searching: HashSet<PanelFamily>,
    pub(crate) choices: Vec<PanelChoice>,
}
