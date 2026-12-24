//! A serial JPEG panel on the fake port.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

#[path = "../tr/encoder.rs"]
mod encoder;
mod journal;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::jpeg_serial::{
    JpegSerialConfig, JpegSerialDriver, JpegSerialLinks, JpegSerialModel,
};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener, StopSignal, TransportKind, UsbId,
};

pub use encoder::{FakeEncoder, pattern};
pub use journal::{case, journal, writes};

/// A write of 5000 ms as the oracle shows it.
pub fn journal_line(data: &[u8]) -> String {
    journal::write_line(5000, data)
}

pub const SAVED_ID: &str = r"USB\VID_33C3&PID_7788\SER1";
pub const IDENTITY: &str = "VMAXB160462*1920S261301227";

pub fn listed(path: &str, instance_id: &str, product: u16) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Serial, instance_id, path);
    info.usb_id = Some(UsbId::new(0x33c3, product));
    info
}

/// A reply frame of the JL carrying `payload` as the answer of command 6.
pub fn reply(payload: &[u8]) -> Vec<u8> {
    ip_panels::jpeg_serial::jl_command(6, payload)
}

pub fn good_reply() -> Vec<u8> {
    reply(br#"{"status":200,"uid":"U1","width":480,"height":960}"#)
}

pub struct Bench {
    pub model: JpegSerialModel,
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub port: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub encoder: Arc<FakeEncoder>,
}

impl Bench {
    /// One panel of `model` on COM5, nothing queued.
    pub fn new(model: JpegSerialModel) -> Self {
        let clock = FakeClock::new();
        let port = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device("COM5", port.clone());
        let enumerator = FakeEnumerator::new();
        let product = model.usb_id().product;
        enumerator.set_devices(vec![listed("COM5", SAVED_ID, product)]);
        let encoder = Arc::new(FakeEncoder::default());
        encoder.sized(1000);
        Self {
            model,
            clock,
            stop: StopSignal::new(),
            port,
            opener,
            enumerator,
            encoder,
        }
    }

    pub fn links(&self) -> JpegSerialLinks {
        JpegSerialLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
        }
    }

    pub fn config(&self) -> JpegSerialConfig {
        JpegSerialConfig {
            model: self.model,
            device_id: SAVED_ID.to_owned(),
            port: "COM5".to_owned(),
            oem_pids: false,
        }
    }

    pub fn driver_with(&self, config: JpegSerialConfig) -> JpegSerialDriver {
        JpegSerialDriver::new(config, self.links(), self.encoder.clone())
    }

    pub fn driver(&self) -> JpegSerialDriver {
        self.driver_with(self.config())
    }

    /// Ten seconds for the exit sequences, so that the close of the oracle keeps
    /// its own deadline.
    pub fn context(&self) -> RunContext<'_> {
        let mut context = RunContext::new(&self.clock, &self.stop);
        context.exit_budget = Duration::from_secs(10);
        context
    }

    /// Queues the greeting of the panel.
    pub fn greet(&self) {
        match self.model {
            JpegSerialModel::Ds916 => self.port.push_read(IDENTITY.as_bytes()),
            _ => self.port.push_read(&good_reply()),
        }
    }

    pub fn open_at(&self, brightness: u8) -> Result<Box<dyn PanelSession>, PanelError> {
        let settings = PanelSettings::with_brightness(brightness);
        self.driver().open(settings, self.context())
    }

    /// Greets and opens at full brightness.
    pub fn open(&self) -> Box<dyn PanelSession> {
        self.greet();
        self.open_at(100).ok().unwrap()
    }
}

/// A frame of one grey, of the size the session asks for.
pub fn fitting(session: &dyn PanelSession, grey: u8) -> Arc<Frame> {
    let description = session.description();
    let (width, height) = (description.width, description.height);
    let data = [grey, grey, grey, 255].repeat((width * height) as usize);
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Opaque);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}
