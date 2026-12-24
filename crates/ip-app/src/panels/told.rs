//! Who a panel said it is, read from its driver once it is open.

use ip_panels::Slot;
use ip_panels::beada::BeadaPanelInfo;
use ip_panels::jpeg_serial::JpegSerialIdentity;
use ip_panels::ms9132::Ms9132Identity;
use ip_panels::thermalright::{IdentitySlot, ThermalrightModel};

/// Where the driver of a panel leaves what it heard.
#[derive(Debug, Clone)]
pub(super) enum Told {
    Nothing,
    Beada(Slot<BeadaPanelInfo>),
    Thermalright(IdentitySlot),
    Jpeg(Slot<JpegSerialIdentity>),
    Bridge(Slot<Ms9132Identity>),
}

/// What of it is shown or saved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Facts {
    /// Firmware version (`BeadaPanel`, Jungle Leopard).
    pub(super) firmware: Option<String>,
    /// The bytes of the answer of a ChiZhu panel (06-27).
    pub(super) details: Option<String>,
    /// The model to save in place of `Unknown`.
    pub(super) learnt: Option<&'static ThermalrightModel>,
    /// The name the panel gives itself.
    pub(super) name: Option<String>,
}

impl Told {
    pub(super) fn facts(&self) -> Facts {
        let mut facts = Facts::default();
        match self {
            Self::Nothing => {}
            Self::Beada(slot) => {
                let info = slot.get();
                facts.firmware = info.map(|info| info.firmware_version.to_string());
            }
            Self::Thermalright(slot) => {
                if let Some(identity) = slot.get() {
                    facts.details = identity.details;
                    facts.learnt = Some(identity.model);
                }
            }
            Self::Jpeg(slot) => {
                if let Some(identity) = slot.get() {
                    facts.firmware = identity.version;
                    facts.name = identity.model;
                }
            }
            Self::Bridge(slot) => {
                facts.name = slot.get().and_then(|identity| identity.name);
            }
        }
        facts
    }
}
