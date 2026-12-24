//! What every driver and search of a family shares, and the links made of it.

use std::sync::Arc;

use ip_panels::beada::{BeadaLinks, ProbeCache};
use ip_panels::jpeg_serial::JpegSerialLinks;
use ip_panels::ms9132::Ms9132Links;
use ip_panels::thermalright::ThermalrightLinks;
use ip_panels::thermaltake::ThermaltakeLinks;
use ip_panels::turing_serial::SerialLinks;
use ip_panels::{Claims, SharedEncoder, UsbLinks};
use ip_render::SkiaJpegEncoder;

use super::Hardware;
use super::time::SystemClock;

/// One for the whole program.
#[derive(Debug)]
pub(super) struct Links {
    pub(super) hardware: Arc<dyn Hardware>,
    /// Which panels are spoken for, over all families.
    claims: Claims,
    probes: ProbeCache,
    pub(super) clock: SystemClock,
}

impl Links {
    pub(super) fn new(hardware: Arc<dyn Hardware>) -> Self {
        Self {
            hardware,
            claims: Claims::default(),
            probes: ProbeCache::default(),
            clock: SystemClock::default(),
        }
    }

    pub(super) fn encoder() -> SharedEncoder {
        Arc::new(SkiaJpegEncoder)
    }

    pub(super) fn beada(&self) -> BeadaLinks {
        BeadaLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
            probes: self.probes.clone(),
        }
    }

    pub(super) fn usb(&self) -> UsbLinks {
        UsbLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
        }
    }

    pub(super) fn serial(&self) -> SerialLinks {
        SerialLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
        }
    }

    pub(super) fn jpeg(&self) -> JpegSerialLinks {
        JpegSerialLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
        }
    }

    pub(super) fn thermalright(&self) -> ThermalrightLinks {
        ThermalrightLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
            claims: self.claims.clone(),
        }
    }

    pub(super) fn thermaltake(&self) -> ThermaltakeLinks {
        ThermaltakeLinks {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
            claims: self.claims.clone(),
        }
    }

    pub(super) fn ms9132(&self) -> Ms9132Links {
        Ms9132Links {
            enumerator: self.hardware.enumerator(),
            opener: self.hardware.opener(),
            claims: self.claims.clone(),
        }
    }
}
