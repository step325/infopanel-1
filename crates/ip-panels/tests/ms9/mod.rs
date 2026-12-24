//! One or two fake MS9132 bridges, each a HID and a bulk interface on one
//! journal.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

mod bridges;
mod journal;
mod oracle;
pub mod replies;
pub mod table;

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, Ms9132Kind, Ms9132Links};
use ip_panels::{Claims, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, Endpoint, EndpointInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener,
    OutEndpoint, StopSignal, TransferType, TransportKind, UsbId,
};

pub use bridges::{at, opened_paths, saved_as, second_fake};
pub use journal::journal;
pub use oracle::{case, edid, queue, queue_as, queue_startup, without_probe};

pub const DS339_ID: &str = r"USB\VID_345F&PID_9132\SER1";

pub fn listed(kind: TransportKind, serial: &str, path: &str) -> DeviceInfo {
    let prefix = match kind {
        TransportKind::Hid => "HID",
        _ => "USB",
    };
    let id = format!(r"{prefix}\VID_345F&PID_9132\{serial}");
    let mut info = DeviceInfo::new(kind, &id, path);
    info.usb_id = Some(UsbId::new(0x345f, 0x9132));
    info.serial_number = Some(serial.to_owned()).filter(|serial| !serial.is_empty());
    info
}

/// The bulk OUT endpoint of the video interface.
pub fn video_endpoint(address: u8) -> EndpointInfo {
    EndpointInfo {
        endpoint: Endpoint::Out(OutEndpoint::new(address)),
        interface: 3,
        transfer: TransferType::Bulk,
        max_packet_size: 512,
    }
}

pub struct Bench {
    pub kind: Ms9132Kind,
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub panel: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub claims: Claims,
    /// The EDID the bridge answers with.
    pub edid: Vec<u8>,
}

impl Bench {
    /// One bridge with serial `SER1`, its EDID that of the kind.
    pub fn new(kind: Ms9132Kind) -> Self {
        let clock = FakeClock::new();
        let panel = FakeDevice::with_clock(clock.clone());
        panel.set_endpoints(vec![video_endpoint(0x04)]);
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device("hid-1", panel.clone());
        opener.set_device("usb-1", panel.clone());
        let enumerator = FakeEnumerator::new();
        enumerator.set_devices(vec![
            listed(TransportKind::Hid, "SER1", "hid-1"),
            listed(TransportKind::Bulk, "SER1", "usb-1"),
        ]);
        let name = match kind {
            Ms9132Kind::Ds339 => "ds339",
            Ms9132Kind::Vmax46 => "vmax",
        };
        Self {
            kind,
            clock,
            stop: StopSignal::new(),
            panel,
            opener,
            enumerator,
            claims: Claims::default(),
            edid: edid(name),
        }
    }

    pub fn links(&self) -> Ms9132Links {
        Ms9132Links {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
            claims: self.claims.clone(),
        }
    }

    pub fn driver(&self) -> Ms9132Driver {
        let config = Ms9132Config {
            kind: self.kind,
            device_id: DS339_ID.to_owned(),
        };
        Ms9132Driver::new(config, self.links())
    }

    pub fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.clock, &self.stop)
    }

    /// Opens at a brightness, the replies already queued.
    pub fn open_with(
        &self,
        mut driver: Ms9132Driver,
        brightness: u8,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        driver.open(PanelSettings::with_brightness(brightness), self.context())
    }

    /// Queues the replies of the probe and of the Windows startup, and opens.
    pub fn open(&self, brightness: u8) -> Box<dyn PanelSession> {
        let name = match self.kind {
            Ms9132Kind::Ds339 => ("ds339.txt", "native"),
            Ms9132Kind::Vmax46 => ("vmax.txt", "default"),
        };
        queue(&self.panel, &self.edid, &case(name.0, name.1));
        self.open_with(self.driver(), brightness).ok().unwrap()
    }
}

/// The gradient of the oracle: red x, green y, blue the high bits.
pub fn gradient(width: u32, height: u32) -> Arc<Frame> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let high = (x >> 8) | ((y >> 8) << 4);
            data.extend_from_slice(&[x as u8, y as u8, high as u8, 255]);
        }
    }
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Opaque);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}

/// The frame the session asks for.
pub fn fitting(session: &dyn PanelSession) -> Arc<Frame> {
    let description = session.description();
    gradient(description.width, description.height)
}
