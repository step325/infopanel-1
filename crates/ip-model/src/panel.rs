//! The configuration of a USB panel, as `settings.xml` holds it: the eight families of
//! `Models/*PanelDevice.cs`. A panel is its model: what a family saves, and what a new
//! device of it starts with, follow from the type of the model.

mod beada;
mod families;
mod models;
mod options;
mod thermalright;

use ip_dotnet::xml::Guid;

use crate::item::enums::XmlName;
use crate::item::properties::{Layout, Properties};
use crate::item::slot::Slot;
use crate::listed::Tagged;

pub use beada::BeadaPanelModel;
pub use families::{
    BeadaDevice, JlDevice, JonsboDevice, LianLiDevice, ThermalrightDevice, ThermaltakeDevice,
    TuringDevice, VmaxDevice,
};
pub use models::{
    DisplayMask, JlPanelModel, JonsboPanelModel, LcdRotation, LianLiPanelModel,
    ThermaltakePanelModel, TuringPanelModel, VmaxPanelModel,
};
pub use options::{StreamSettings, ThermalrightOptions, VmaxOptions};
pub use thermalright::ThermalrightPanelModel;

/// What every family saves, apart from the model. A new device is disabled, with no
/// profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceBase {
    /// The identifier the system gives the panel.
    pub device_id: String,
    /// Where it is plugged in: a USB path or a serial port.
    pub device_location: String,
    /// Whether the panel is driven.
    pub enabled: bool,
    /// The profile it shows.
    pub profile_guid: Guid,
    /// How the picture is turned.
    pub rotation: LcdRotation,
    /// From 0 to 100; the VMAX ones stop at 99.
    pub brightness: i32,
}

impl Default for DeviceBase {
    fn default() -> Self {
        Self {
            device_id: String::new(),
            device_location: String::new(),
            enabled: false,
            profile_guid: Guid::default(),
            rotation: LcdRotation::RotateNone,
            brightness: 100,
        }
    }
}

/// The model of one family of panels.
pub trait PanelModel: Clone + std::fmt::Debug + PartialEq {
    /// What only this family saves.
    type Options: Clone + std::fmt::Debug + PartialEq;

    /// A device as the constructor of the C# class makes it, which is also what an
    /// element missing from the file stands for.
    fn new_device() -> PanelDevice<Self>;
}

/// One configured panel.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelDevice<M: PanelModel> {
    /// What every family saves.
    pub base: DeviceBase,
    /// The model, which also tells the family.
    pub model: M,
    /// What only this family saves.
    pub options: M::Options,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl<M: PanelModel> Default for PanelDevice<M> {
    fn default() -> Self {
        M::new_device()
    }
}

/// The properties only one family has.
pub(crate) trait Options {
    /// Their element names, in order.
    const NAMES: &'static [&'static str];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>>;
}

/// How a family is stored.
pub(crate) trait Family: PanelModel + XmlName {
    /// Name of the element of a device.
    const TAG: &'static str;
    /// The values the setter of `Brightness` keeps it in.
    const BRIGHTNESS: (i32, i32) = (i32::MIN, i32::MAX);
}

impl<M: Family> Tagged for PanelDevice<M>
where
    M::Options: Options,
{
    const TAG: &'static str = M::TAG;
}

impl<M: Family> Properties for PanelDevice<M>
where
    M::Options: Options,
{
    const NAMES: &'static [&'static [&'static str]] = &[
        &["DeviceId", "DeviceLocation", "Model", "Enabled"],
        &["ProfileGuid", "Rotation", "Brightness"],
        <M::Options as Options>::NAMES,
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        let (least, most) = M::BRIGHTNESS;
        Some(match name {
            "DeviceId" => Slot::Text(&mut self.base.device_id),
            "DeviceLocation" => Slot::Text(&mut self.base.device_location),
            "Model" => Slot::Enum(&mut self.model),
            "Enabled" => Slot::Bool(&mut self.base.enabled),
            "ProfileGuid" => Slot::Field(&mut self.base.profile_guid),
            "Rotation" => Slot::Enum(&mut self.base.rotation),
            "Brightness" => Slot::Clamped(&mut self.base.brightness, least, most),
            _ => return self.options.slot(name),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
