//! Interfaces with a place, two bridges of them, and what was opened.

use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, Ms9132Kind};
use ip_transport::{DeviceInfo, FakeDevice, TransportKind};

use super::{Bench, listed, video_endpoint};

/// An interface with a name of its own and a place.
pub fn at(kind: TransportKind, serial: &str, path: &str, location: Option<&str>) -> DeviceInfo {
    let mut info = listed(kind, serial, path);
    info.instance_id = format!(r"{}\{path}", info.instance_id);
    info.location = location.map(str::to_owned);
    info
}

/// Makes `hid-2`/`usb-2` answer on a second fake, the one returned.
pub fn second_fake(bench: &Bench) -> FakeDevice {
    let other = FakeDevice::with_clock(bench.clock.clone());
    other.set_endpoints(vec![video_endpoint(0x04)]);
    bench.opener.set_device("hid-2", other.clone());
    bench.opener.set_device("usb-2", other.clone());
    other
}

/// A DS339 driver of the panel saved as `device_id`.
pub fn saved_as(bench: &Bench, device_id: &str) -> Ms9132Driver {
    let config = Ms9132Config {
        kind: Ms9132Kind::Ds339,
        device_id: device_id.to_owned(),
    };
    Ms9132Driver::new(config, bench.links())
}

pub fn opened_paths(bench: &Bench) -> Vec<String> {
    let openings = bench.opener.openings().into_iter();
    openings.map(|opening| opening.path).collect()
}
