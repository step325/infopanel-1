//! USB panels made up of the fakes of `ip-transport`, and a program that finds
//! them in place of those of this computer.

// The devices have fields that are kept of the file: they are changed, not built.
#![allow(dead_code, clippy::unwrap_used, clippy::field_reassign_with_default)]

use std::sync::Arc;

use ip_app::app::Wiring;
use ip_model::{Listed, Settings, TuringDevice, TuringPanelModel};
use ip_panels::turing_serial::TuringSerialModel;
use ip_store::{DataDir, Store, fresh_settings};
use ip_transport::{DeviceInfo, FakeDevice, TransportKind};

use crate::common::{Bench, DEMO, Scratch, wiring};

/// A bench with a Turing 3.5" on COM3, which says nothing and takes all.
pub fn with_turing(id: &str) -> (Bench, FakeDevice) {
    let bench = Bench::default();
    let port = FakeDevice::new();
    bench.opener.set_device("COM3", port.clone());
    bench.devices.set_devices(vec![serial_port(id, "COM3")]);
    (bench, port)
}

/// How many times a port or a device has been opened.
pub fn openings(bench: &Bench) -> usize {
    bench.opener.openings().len()
}

/// The port of a Turing 3.5".
pub fn serial_port(id: &str, port: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Serial, id, port);
    info.usb_id = Some(TuringSerialModel::Turing35.usb_id());
    info
}

/// The saved entry of that panel, showing the demo profile.
pub fn turing_entry(id: &str, port: &str) -> Listed<TuringDevice> {
    let mut device = TuringDevice::default();
    device.model = TuringPanelModel::Turing35;
    device.base.device_id = id.to_owned();
    device.base.device_location = port.to_owned();
    device.base.enabled = true;
    device.base.profile_guid = DEMO.parse().unwrap();
    Listed::Known(device)
}

/// The demo data with the settings changed by `change`, and `bench` for hardware.
pub fn program(scratch: &Scratch, bench: &Bench, change: impl FnOnce(&mut Settings)) -> Wiring {
    let mut wiring = wiring(scratch);
    wiring.hardware = Arc::new(bench.clone());
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    let mut settings = fresh_settings();
    change(&mut settings);
    store.save_settings(&settings).unwrap();
    wiring
}
