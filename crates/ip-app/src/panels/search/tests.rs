//! The searches over made-up hardware.

use std::sync::Arc;

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, FakeEnumerator, FakeOpener, StopSignal,
    TransportKind, UsbId,
};
use ip_ui::PanelFamily;

use super::Search;
use crate::panels::Hardware;
use crate::panels::links::Links;

#[derive(Debug, Default)]
struct Bench {
    devices: FakeEnumerator,
    opener: FakeOpener,
}

impl Hardware for Bench {
    fn enumerator(&self) -> Box<dyn DeviceEnumerator> {
        Box::new(self.devices.clone())
    }

    fn opener(&self) -> Box<dyn DeviceOpener> {
        Box::new(self.opener.clone())
    }

    fn judges_drivers(&self) -> bool {
        true
    }
}

fn bulk(vendor: u16, product: u16, id: &str, driver: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Bulk, id, id);
    info.usb_id = Some(UsbId::new(vendor, product));
    info.location = Some(format!("Port {id}"));
    info.driver = Some(driver.to_owned());
    info
}

fn search(devices: &FakeEnumerator) -> Search {
    let bench = Bench {
        devices: devices.clone(),
        opener: FakeOpener::new(),
    };
    let links = Links::new(Arc::new(bench));
    Search::new(Arc::new(links), StopSignal::new())
}

/// UI-76: a panel with another driver than WinUSB is listed as unknown with the
/// driver to tell; one that no program reaches is only told.
#[test]
fn a_wrong_thermalright_driver_is_found() {
    let devices = FakeEnumerator::new();
    devices.set_devices(vec![bulk(0x87ad, 0x70db, "a", "libusb0")]);
    devices.set_without_usb_driver(vec![bulk(0x87ad, 0x70db, "b", "usbccgp")]);
    let found = search(&devices).run(PanelFamily::Thermalright).unwrap();
    let [panel] = found.panels.as_slice() else {
        panic!("{:?}", found.panels);
    };
    assert_eq!(panel.model, "Unknown");
    assert_eq!(panel.driver_issue.as_deref(), Some("libusb0"));
    assert_eq!(found.warnings, ["usbccgp"]);
}

/// 06-04 and the like: nothing connected is nothing found, for every family.
#[test]
fn every_family_can_be_searched() {
    let devices = FakeEnumerator::new();
    let families = [
        PanelFamily::Beada,
        PanelFamily::Turing,
        PanelFamily::LianLi,
        PanelFamily::Thermalright,
        PanelFamily::Thermaltake,
        PanelFamily::Jl,
        PanelFamily::Jonsbo,
        PanelFamily::Vmax,
    ];
    for family in families {
        let found = search(&devices).run(family).unwrap();
        assert!(found.panels.is_empty(), "{family:?}");
    }
}
