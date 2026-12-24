//! The lists of configured panels, one for each family.

use crate::item::slot::Slot;
use crate::listed::Listed;
use crate::{
    BeadaDevice, JlDevice, JonsboDevice, LianLiDevice, ThermalrightDevice, ThermalrightPanelModel,
    ThermaltakeDevice, TuringDevice, VmaxDevice,
};

/// The configured panels. What a list holds that is not a readable device is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelDevices {
    /// `BeadaPanel`.
    pub beada: Vec<Listed<BeadaDevice>>,
    /// Turing.
    pub turing: Vec<Listed<TuringDevice>>,
    /// Lian Li.
    pub lian_li: Vec<Listed<LianLiDevice>>,
    /// Thermalright.
    pub thermalright: Vec<Listed<ThermalrightDevice>>,
    /// Thermaltake.
    pub thermaltake: Vec<Listed<ThermaltakeDevice>>,
    /// JL.
    pub jl: Vec<Listed<JlDevice>>,
    /// Jonsbo.
    pub jonsbo: Vec<Listed<JonsboDevice>>,
    /// VMAX.
    pub vmax: Vec<Listed<VmaxDevice>>,
}

impl PanelDevices {
    pub(super) const NAMES: &'static [&'static str] = &[
        "BeadaPanelDevices",
        "TuringPanelDevices",
        "LianLiPanelDevices",
        "ThermalrightPanelDevices",
        "ThermaltakePanelDevices",
        "JlPanelDevices",
        "JonsboPanelDevices",
        "VmaxPanelDevices",
    ];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(Slot::Field(match name {
            "BeadaPanelDevices" => &mut self.beada,
            "TuringPanelDevices" => &mut self.turing,
            "LianLiPanelDevices" => &mut self.lian_li,
            "ThermalrightPanelDevices" => &mut self.thermalright,
            "ThermaltakePanelDevices" => &mut self.thermaltake,
            "JlPanelDevices" => &mut self.jl,
            "JonsboPanelDevices" => &mut self.jonsbo,
            "VmaxPanelDevices" => &mut self.vmax,
            _ => return None,
        }))
    }

    /// Gives the Thermalright models their current name, as reading does in .NET.
    pub(super) fn normalize(&mut self) {
        for listed in &mut self.thermalright {
            let Listed::Known(device) = listed else {
                continue;
            };
            if device.model == ThermalrightPanelModel::TrofeoVision686 {
                device.model = ThermalrightPanelModel::TrofeoVision;
            }
        }
    }
}
