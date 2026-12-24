//! A fake Thermaltake panel on the fake HID.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, reason = "each test file uses its own part")]

#[path = "../tr/encoder.rs"]
mod encoder;
mod wire;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::thermaltake::{
    Claims, ThermaltakeConfig, ThermaltakeDriver, ThermaltakeLinks, ThermaltakeModel,
};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener, Operation, ReportLengths,
    StopSignal, TransportKind, UsbId,
};

pub use encoder::FakeEncoder;
#[allow(unused_imports, reason = "each test file uses its own part")]
pub use wire::{bytes, hex, journal, parts, trimmed, undated};

pub const PATH: &str = r"\\?\hid#vid_264a&pid_2347#7&1a2b&0&0000#{guid}";
pub const DEVICE_ID: &str = r"VID_264A&PID_2347\7&1A2B&0&0000";

pub fn model() -> &'static ThermaltakeModel {
    ThermaltakeModel::from_enum_name("ToughLiquid6Inch").unwrap()
}

pub fn info(path: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Hid, path, path);
    info.usb_id = Some(UsbId::new(0x264a, 0x2347));
    info.report_lengths = Some(ReportLengths {
        input: 1024,
        output: 1024,
        feature: 0,
    });
    info
}

/// A reply of the panel that accepts a command.
pub fn accepted() -> Vec<u8> {
    let mut reply = b"HTTP 200 OK\r\n".to_vec();
    reply.resize(1024, 0);
    reply
}

pub struct Bench {
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub panel: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub claims: Claims,
    pub encoder: Arc<FakeEncoder>,
    pub exit_budget: Duration,
}

impl Bench {
    pub fn new() -> Self {
        let clock = FakeClock::new();
        let panel = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device(PATH, panel.clone());
        let enumerator = FakeEnumerator::new();
        enumerator.set_devices(vec![info(PATH)]);
        Self {
            clock,
            stop: StopSignal::new(),
            panel,
            opener,
            enumerator,
            claims: Claims::default(),
            encoder: Arc::default(),
            exit_budget: Duration::from_secs(3),
        }
    }

    pub fn links(&self) -> ThermaltakeLinks {
        ThermaltakeLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
            claims: self.claims.clone(),
        }
    }

    pub fn driver_saved(&self, device_id: &str) -> ThermaltakeDriver {
        let config = ThermaltakeConfig {
            device_id: device_id.to_owned(),
            model: model(),
        };
        ThermaltakeDriver::new(config, self.links(), self.encoder.clone())
    }

    pub fn context(&self) -> RunContext<'_> {
        let mut context = RunContext::new(&self.clock, &self.stop);
        context.exit_budget = self.exit_budget;
        context
    }

    pub fn open(&self) -> Result<Box<dyn PanelSession>, PanelError> {
        let settings = PanelSettings::default();
        self.driver_saved(DEVICE_ID).open(settings, self.context())
    }

    /// Accepts both commands of the handshake and opens.
    pub fn greeted(&self) -> Box<dyn PanelSession> {
        self.panel.push_read(&accepted());
        self.panel.push_read(&accepted());
        self.open().ok().unwrap()
    }

    pub fn send(&self, session: &mut dyn PanelSession) -> Result<(), PanelError> {
        let description = session.description();
        let (width, height) = (description.width, description.height);
        let data = [0, 0, 0, 255].repeat((width * height) as usize);
        let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Opaque);
        let frame = Frame::new(width, height, format, alpha, data).unwrap();
        session.send(&frame, self.context())
    }

    /// The reports written, without their number.
    pub fn reports(&self) -> Vec<Vec<u8>> {
        let operations = self.panel.operations().into_iter();
        operations
            .filter_map(|operation| match operation {
                Operation::HidWrite { data, .. } => Some(data),
                _ => None,
            })
            .collect()
    }
}
