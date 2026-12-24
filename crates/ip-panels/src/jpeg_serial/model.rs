//! The models of the two databases (`JDB`, `JLDB`).

use std::ops::RangeInclusive;

use ip_transport::{DeviceInfo, SerialSettings, TransportKind, UsbId};

/// The vendor of all of them (Artinchip).
const VENDOR: u16 = 0x33c3;

/// Products of the other brands with the same firmware (`JLDB:17-24`). The C#
/// cites them and recognizes none: they are an option.
pub const JL_OEM_PIDS: RangeInclusive<u16> = 0x7791..=0x7810;
/// In that range, but a variant with another protocol.
const SPI_VARIANT: u16 = 0x7793;

/// A serial panel fed with JPEG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JpegSerialModel {
    /// Jonsbo DS916.
    Ds916,
    /// Jungle Leopard Chill Arc 360.
    ChillArc360,
    /// The 1920x462 strip of the same firmware. No search gives it: it has the
    /// identifiers of the Chill Arc, and says its size itself.
    StripDisplay,
}

impl JpegSerialModel {
    /// Every model.
    pub const ALL: [Self; 3] = [Self::Ds916, Self::ChillArc360, Self::StripDisplay];

    /// The name in the settings file.
    #[must_use]
    pub const fn enum_name(self) -> &'static str {
        match self {
            Self::Ds916 => "DS916",
            Self::ChillArc360 => "ChillArc360",
            Self::StripDisplay => "StripDisplay",
        }
    }

    /// The model of a name of the settings file.
    #[must_use]
    pub fn from_enum_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|model| model.enum_name() == name)
    }

    /// Name shown to the user.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ds916 => "Jonsbo DS916",
            Self::ChillArc360 => "JL Chill Arc 360",
            Self::StripDisplay => "JL Strip Display",
        }
    }

    /// Width and height of the database; the panel may say others.
    #[must_use]
    pub const fn size(self) -> (u32, u32) {
        match self {
            Self::Ds916 => (462, 1920),
            Self::ChillArc360 => (480, 960),
            Self::StripDisplay => (1920, 462),
        }
    }

    /// Largest JPEG sent.
    #[must_use]
    pub const fn max_jpeg_bytes(self) -> usize {
        match self {
            Self::Ds916 => 256 * 1024,
            Self::ChillArc360 | Self::StripDisplay => 80 * 1024,
        }
    }

    /// Frame rate of a panel just found.
    #[must_use]
    pub const fn default_fps(self) -> u32 {
        match self {
            Self::Ds916 => 25,
            Self::ChillArc360 => 30,
            Self::StripDisplay => 60,
        }
    }

    /// VID and PID.
    #[must_use]
    pub const fn usb_id(self) -> UsbId {
        let product = match self {
            Self::Ds916 => 0xf101,
            Self::ChillArc360 | Self::StripDisplay => 0x7788,
        };
        UsbId::new(VENDOR, product)
    }

    /// Whether it speaks the Jungle Leopard commands.
    pub(super) const fn is_jl(self) -> bool {
        !matches!(self, Self::Ds916)
    }

    /// The baud rate is nominal for the DS916 (`JSD:28-30`).
    pub(super) const fn settings(self) -> SerialSettings {
        let baud = if self.is_jl() { 2_000_000 } else { 9600 };
        SerialSettings::new(baud).with_dtr_rts()
    }
}

/// Whether a listed port is one of `model`, with the products of the other
/// brands when `oem_pids` is set.
#[must_use]
pub fn is_port_of(info: &DeviceInfo, model: JpegSerialModel, oem_pids: bool) -> bool {
    let Some(found) = info.usb_id.filter(|_| info.kind == TransportKind::Serial) else {
        return false;
    };
    let other_brand = oem_pids
        && model.is_jl()
        && found.vendor == VENDOR
        && JL_OEM_PIDS.contains(&found.product)
        && found.product != SPI_VARIANT;
    found == model.usb_id() || other_brand
}
