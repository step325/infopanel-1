//! A fake Thermalright panel on the fake USB and HID.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

mod devices;
mod encoder;
mod journal;
mod newer;
mod oracle;
mod slow;

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::thermalright::{
    Claims, ThermalrightConfig, ThermalrightDriver, ThermalrightLinks, ThermalrightModel,
};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, Endpoint, EndpointInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener,
    InEndpoint, OutEndpoint, ReportLengths, StopSignal, TransferType, TransportError,
    TransportKind, UsbId,
};

pub use devices::{TROFEO_BULK, bulk_at, connect, open, opened_paths, saved_at};
pub use encoder::{FakeEncoder, pattern};
pub use journal::{journal, line};
pub use newer::{DISK, DISK_PATH, raw_frame, scsi_disk};
pub use oracle::{CHIZHU, Case, TROFEO, cases, chizhu_reply, trofeo_reply};
pub use slow::SlowOpener;

pub const CHIZHU_PANEL: &str = r"USB\VID_87AD&PID_70DB\ABC123";
pub const HID_PANEL: &str = r"HID\VID_0416&PID_5302";

pub fn model(name: &str) -> &'static ThermalrightModel {
    ThermalrightModel::from_enum_name(name).unwrap()
}

pub fn hid_info(path: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Hid, HID_PANEL, path);
    info.usb_id = Some(UsbId::new(0x0416, 0x5302));
    info.report_lengths = Some(ReportLengths {
        input: 512,
        output: 512,
        feature: 0,
    });
    info
}

pub fn bulk_info(id: &str, path: &str, usb_id: UsbId) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Bulk, id, path);
    info.usb_id = Some(usb_id);
    info
}

/// The endpoints of each interface, by address.
pub fn endpoints(interfaces: &[Vec<u8>]) -> Vec<EndpointInfo> {
    let mut all = Vec::new();
    for (interface, addresses) in interfaces.iter().enumerate() {
        for &address in addresses {
            let endpoint = match address & 0x80 {
                0 => Endpoint::Out(OutEndpoint::new(address)),
                _ => Endpoint::In(InEndpoint::new(address)),
            };
            all.push(EndpointInfo {
                endpoint,
                interface: interface as u8,
                transfer: TransferType::Bulk,
                max_packet_size: 512,
            });
        }
    }
    all
}

pub struct Bench {
    pub saved: Option<&'static ThermalrightModel>,
    pub device_id: String,
    pub flicker_fix: bool,
    pub location: String,
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub panel: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub claims: Claims,
    pub encoder: Arc<FakeEncoder>,
}

impl Bench {
    fn listed(saved: Option<&'static ThermalrightModel>, info: DeviceInfo) -> Self {
        let clock = FakeClock::new();
        let panel = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device(&info.path, panel.clone());
        let device_id = info.instance_id.clone();
        let enumerator = FakeEnumerator::new();
        let location = info.path.clone();
        enumerator.set_devices(vec![info]);
        Self {
            saved,
            device_id,
            flicker_fix: false,
            location,
            clock,
            stop: StopSignal::new(),
            panel,
            opener,
            enumerator,
            claims: Claims::default(),
            encoder: Arc::default(),
        }
    }

    /// A ChiZhu panel; `saved` is none for the `Unknown` of the settings.
    pub fn chizhu(saved: Option<&'static ThermalrightModel>) -> Self {
        let info = bulk_info(CHIZHU_PANEL, "usb-1", UsbId::new(0x87ad, 0x70db));
        Self::listed(saved, info)
    }

    /// A Trofeo panel on HID, with no bulk interface.
    pub fn trofeo(saved: &str) -> Self {
        Self::listed(Some(model(saved)), hid_info("hid-1"))
    }

    /// Adds the bulk interface of the composite device, on the same journal.
    pub fn with_bulk(self, interfaces: &[Vec<u8>]) -> Self {
        let usb_id = UsbId::new(0x0416, 0x5302);
        let bulk = bulk_info(r"USB\VID_0416&PID_5302\1", "usb-2", usb_id);
        self.enumerator.set_devices(vec![hid_info("hid-1"), bulk]);
        self.opener.set_device("usb-2", self.panel.clone());
        self.panel.set_endpoints(endpoints(interfaces));
        self
    }

    pub fn links(&self) -> ThermalrightLinks {
        ThermalrightLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
            claims: self.claims.clone(),
        }
    }

    pub fn config(&self) -> ThermalrightConfig {
        ThermalrightConfig {
            device_id: self.device_id.clone(),
            location: self.location.clone(),
            model: self.saved,
            mask: None,
            flicker_fix: self.flicker_fix,
        }
    }

    pub fn driver_with(&self, links: ThermalrightLinks) -> ThermalrightDriver {
        ThermalrightDriver::new(self.config(), links, self.encoder.clone())
    }

    pub fn driver(&self) -> ThermalrightDriver {
        self.driver_with(self.links())
    }

    pub fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.clock, &self.stop)
    }

    pub fn open(&self) -> Result<Box<dyn PanelSession>, PanelError> {
        self.driver().open(PanelSettings::default(), self.context())
    }

    /// Queues a plain reply of the model and opens.
    pub fn greeted(&self) -> Box<dyn PanelSession> {
        match self.location.starts_with("hid") {
            true => self.panel.push_read(&trofeo_reply(0x77)),
            false => self.panel.push_read(&chizhu_reply("SSCRM-V1", 4, 1)),
        }
        self.open().ok().unwrap()
    }
}

/// An opaque RGBA frame of one colour, as the renderer gives it.
pub fn frame(width: u32, height: u32, color: [u8; 3]) -> Arc<Frame> {
    let [r, g, b] = color;
    let data = [r, g, b, 255].repeat((width * height) as usize);
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Opaque);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}

/// A frame of the size the session asks for.
pub fn fitting(session: &dyn PanelSession, color: [u8; 3]) -> Arc<Frame> {
    let description = session.description();
    frame(description.width, description.height, color)
}
