//! The searches over made-up hardware.

use ip_transport::FakeEnumerator;
use ip_ui::PanelFamily;

mod devices;
mod families;
mod halves;

use devices::{Bench, bulk, search_of};

fn search(devices: &FakeEnumerator) -> super::Search {
    search_of(Bench {
        devices: devices.clone(),
        ..Bench::default()
    })
}

fn driven(vendor: u16, product: u16, id: &str, driver: &str) -> ip_transport::DeviceInfo {
    let mut info = bulk((vendor, product), id, &format!("Port {id}"));
    info.driver = Some(driver.to_owned());
    info
}

/// UI-76: a panel with another driver than WinUSB is listed as unknown with the
/// driver to tell; one that no program reaches is only told.
#[test]
fn a_wrong_thermalright_driver_is_found() {
    let devices = FakeEnumerator::new();
    devices.set_devices(vec![driven(0x87ad, 0x70db, "a", "libusb0")]);
    devices.set_without_usb_driver(vec![driven(0x87ad, 0x70db, "b", "usbccgp")]);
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
