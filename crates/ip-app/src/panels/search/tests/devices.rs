//! Made-up devices as each family lists them.

use std::sync::Arc;

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, FakeEnumerator, FakeOpener, StopSignal, Timeout,
    TransportError, TransportKind, UsbId,
};

use super::super::Search;
use crate::panels::Hardware;
use crate::panels::links::Links;

/// A list that cannot be read for the kinds named.
#[derive(Debug)]
struct Blind {
    listed: FakeEnumerator,
    unreadable: Vec<TransportKind>,
}

impl DeviceEnumerator for Blind {
    fn devices(
        &mut self,
        kind: TransportKind,
        timeout: Timeout,
    ) -> Result<Vec<DeviceInfo>, TransportError> {
        if self.unreadable.contains(&kind) {
            return Err(TransportError::Unsupported);
        }
        self.listed.devices(kind, timeout)
    }

    fn without_usb_driver(&mut self, timeout: Timeout) -> Result<Vec<DeviceInfo>, TransportError> {
        self.listed.without_usb_driver(timeout)
    }
}

#[derive(Debug, Default)]
pub(super) struct Bench {
    pub(super) devices: FakeEnumerator,
    pub(super) opener: FakeOpener,
    pub(super) unreadable: Vec<TransportKind>,
}

impl Hardware for Bench {
    fn enumerator(&self) -> Box<dyn DeviceEnumerator> {
        Box::new(Blind {
            listed: self.devices.clone(),
            unreadable: self.unreadable.clone(),
        })
    }

    fn opener(&self) -> Box<dyn DeviceOpener> {
        Box::new(self.opener.clone())
    }

    fn judges_drivers(&self) -> bool {
        true
    }
}

pub(super) fn search_of(bench: Bench) -> Search {
    let links = Links::new(Arc::new(bench));
    Search::new(Arc::new(links), StopSignal::new())
}

pub(super) fn device(
    kind: TransportKind,
    (vendor, product): (u16, u16),
    id: &str,
    path: &str,
) -> DeviceInfo {
    let mut info = DeviceInfo::new(kind, id, path);
    info.usb_id = Some(UsbId::new(vendor, product));
    info
}

/// A USB device for bulk transfers, plugged in at `location`.
pub(super) fn bulk(usb: (u16, u16), id: &str, location: &str) -> DeviceInfo {
    let mut info = device(TransportKind::Bulk, usb, id, id);
    info.location = Some(location.to_owned());
    info
}

pub(super) fn port(usb: (u16, u16), id: &str, com: &str) -> DeviceInfo {
    device(TransportKind::Serial, usb, id, com)
}

/// The two interfaces of one MS9132 bridge with the serial number `SER1`.
pub(super) fn bridge() -> [DeviceInfo; 2] {
    let listed = |kind, prefix: &str, path: &str| {
        let id = format!(r"{prefix}\VID_345F&PID_9132\SER1");
        let mut info = device(kind, (0x345f, 0x9132), &id, path);
        info.serial_number = Some("SER1".to_owned());
        info
    };
    [
        listed(TransportKind::Hid, "HID", "hid-1"),
        listed(TransportKind::Bulk, "USB", "usb-1"),
    ]
}
