//! The protocol a driver follows, taken from the model saved or last answered.

use ip_transport::DeviceInfo;

use super::discovery::{bulk_at, is_trofeo_hid, is_usblcd};
use super::opened::Opened;
use super::{
    ALI_USB_ID, CHIZHU_USB_ID, LyChip, Protocol, ThermalrightConfig, ThermalrightLinks,
    ThermalrightModel, Transport, ali_link, chizhu_link, ly_link, scsi_link, trofeo_link,
};
use crate::{PanelError, RunContext};

/// The protocol of a panel; all but ChiZhu keep the model, which the answer may
/// leave in place.
#[derive(Clone, Copy)]
pub(super) enum Family {
    ChiZhu,
    Trofeo(&'static ThermalrightModel),
    Ly(LyChip, &'static ThermalrightModel),
    Ali(&'static ThermalrightModel),
    Scsi(&'static ThermalrightModel),
}

/// What an opening needs besides the devices.
#[derive(Clone, Copy)]
pub(super) struct Ways {
    /// Whether a Trofeo moves to its bulk interface.
    pub switches: bool,
    /// Whether an LY picture leaves in one transfer.
    pub whole: bool,
}

impl Family {
    pub fn of(model: Option<&'static ThermalrightModel>) -> Self {
        let Some(model) = model else {
            return Self::ChiZhu;
        };
        match (model.transport, model.protocol) {
            (Transport::Scsi, _) => Self::Scsi(model),
            (Transport::Hid, _) => Self::Trofeo(model),
            (Transport::WinUsb, Protocol::TrofeoBulk) => Self::Ly(LyChip::Ly, model),
            (Transport::WinUsb, Protocol::TrofeoBulkLy1) => Self::Ly(LyChip::Ly1, model),
            (Transport::WinUsb, Protocol::Ali) => Self::Ali(model),
            // No model speaks Trofeo over WinUSB alone (`TDT:883-954`).
            (Transport::WinUsb, Protocol::ChiZhu | Protocol::Trofeo) => Self::ChiZhu,
        }
    }

    /// The same way of reaching the panel, with the model that answered: what a
    /// silent opening takes for granted from now on.
    pub fn knowing(self, model: &'static ThermalrightModel) -> Self {
        match self {
            Self::ChiZhu => Self::ChiZhu,
            Self::Trofeo(_) => Self::Trofeo(model),
            Self::Ly(chip, _) => Self::Ly(chip, model),
            Self::Ali(_) => Self::Ali(model),
            Self::Scsi(_) => Self::Scsi(model),
        }
    }

    pub fn recognizes(self, info: &DeviceInfo, saved_id: &str) -> bool {
        match self {
            Self::ChiZhu => bulk_at(info, CHIZHU_USB_ID, saved_id),
            Self::Trofeo(_) => is_trofeo_hid(info),
            Self::Ly(chip, _) => bulk_at(info, chip.usb_id(), saved_id),
            Self::Ali(_) => bulk_at(info, ALI_USB_ID, saved_id),
            Self::Scsi(_) => is_usblcd(info),
        }
    }

    /// Opens the panel and hears it. `reached` tells whether the device was
    /// opened (and, for a disk, initialised or heard still booting), however
    /// the rest went.
    pub fn open(
        self,
        links: &mut ThermalrightLinks,
        config: &ThermalrightConfig,
        ways: Ways,
        reached: &mut bool,
        context: RunContext<'_>,
    ) -> Result<Opened, PanelError> {
        match self {
            Self::ChiZhu => chizhu_link::open(links, config, reached, context),
            Self::Trofeo(saved) => {
                let wanted = (saved, ways.switches);
                trofeo_link::open(links, config, wanted, reached, context)
            }
            Self::Ly(chip, saved) => {
                let wanted = (chip, saved, ways.whole);
                ly_link::open(links, config, wanted, reached, context)
            }
            Self::Ali(saved) => ali_link::open(links, config, saved, reached, context),
            Self::Scsi(saved) => scsi_link::open(links, config, saved, reached, context),
        }
    }
}
