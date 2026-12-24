//! Several devices listed at once, and the drivers that choose among them.

use ip_panels::thermalright::{ThermalrightConfig, ThermalrightDriver};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::{DeviceInfo, FakeDevice, UsbId};

use super::{Bench, HID_PANEL, bulk_info, model, trofeo_reply};

/// The vendor and product of a Trofeo, on HID and on bulk.
pub const TROFEO_BULK: UsbId = UsbId::new(0x0416, 0x5302);

/// A bulk interface at a place.
pub fn bulk_at(path: &str, location: &str) -> DeviceInfo {
    let mut info = bulk_info(path, path, TROFEO_BULK);
    info.location = Some(location.to_owned());
    info
}

/// The listed devices, each with its own fake.
pub fn connect(bench: &Bench, devices: Vec<DeviceInfo>) -> Vec<FakeDevice> {
    let fakes = devices.iter().map(|info| {
        let fake = FakeDevice::with_clock(bench.clock.clone());
        for _ in 0..3 {
            fake.push_read(&trofeo_reply(0x80));
        }
        bench.opener.set_device(&info.path, fake.clone());
        fake
    });
    let fakes = fakes.collect();
    bench.enumerator.set_devices(devices);
    fakes
}

/// The driver of a Trofeo saved at `path`.
pub fn saved_at(bench: &Bench, path: &str) -> ThermalrightDriver {
    let config = ThermalrightConfig {
        device_id: HID_PANEL.to_owned(),
        location: path.to_owned(),
        model: Some(model("TrofeoVision")),
        mask: None,
        flicker_fix: false,
    };
    ThermalrightDriver::new(config, bench.links(), bench.encoder.clone())
}

pub fn open(
    bench: &Bench,
    driver: &mut ThermalrightDriver,
) -> Result<Box<dyn PanelSession>, PanelError> {
    driver.open(PanelSettings::default(), bench.context())
}

pub fn opened_paths(bench: &Bench) -> Vec<String> {
    let openings = bench.opener.openings().into_iter();
    openings.map(|opening| opening.path).collect()
}
