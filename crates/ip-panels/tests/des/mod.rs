//! A fake Turing USB or Lian Li screen on the fake USB, and its journal in the
//! form of `tools/oracle/turing`.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "helpers of the tests, one of which plays a broken encoder"
)]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

mod encoder;
mod journal;

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::{
    DesUsbDriver, DesUsbModel, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    UsbLinks, lianli, turing_usb,
};
use ip_transport::{
    DeviceInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener, StopSignal, TransportError,
    TransportKind,
};

pub use encoder::{BLACK, FakeEncoder, Fault, RED};
pub use journal::{commands, journal, observed, plain};

pub const SAVED_ID: &str = r"USB\VID_1CBE&PID_0088\ABC123";
pub const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

/// The 8.8" of one family, the model of the oracle sessions.
pub fn model(lian_li: bool) -> &'static DesUsbModel {
    match lian_li {
        true => &lianli::MODELS[0],
        false => &turing_usb::MODELS[0],
    }
}

/// The settings of a screen of these families as the oracle saves them, at the
/// 30 frames per second that are the default of the C#.
pub fn saved(brightness: u8) -> PanelSettings {
    PanelSettings {
        brightness,
        target_fps: 30,
        ..PanelSettings::default()
    }
}

/// The silence that ends the flush of an exchange, then its answer.
pub fn answer(panel: &FakeDevice, reply: Option<&[u8]>) {
    panel.push_read_error(TIMED_OUT);
    match reply {
        Some(data) => panel.push_read(data),
        None => panel.push_read_error(TIMED_OUT),
    }
}

/// An answer of 512 bytes with the buffer level of the Lian Li in byte 8.
pub fn level(level: u8) -> Vec<u8> {
    let mut reply = vec![0; 512];
    reply[8] = level;
    reply
}

pub struct Bench {
    pub lian_li: bool,
    pub model: &'static DesUsbModel,
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub panel: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub encoder: Arc<FakeEncoder>,
}

impl Bench {
    pub fn new(lian_li: bool) -> Self {
        Self::of(lian_li, model(lian_li))
    }

    /// One screen of `model` listed, nothing queued.
    pub fn of(lian_li: bool, model: &'static DesUsbModel) -> Self {
        let clock = FakeClock::new();
        let panel = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device("usb-1", panel.clone());
        let mut info = DeviceInfo::new(TransportKind::Bulk, SAVED_ID, "usb-1");
        info.usb_id = Some(model.usb_id());
        let enumerator = FakeEnumerator::new();
        enumerator.set_devices(vec![info]);
        Self {
            lian_li,
            model,
            clock,
            stop: StopSignal::new(),
            panel,
            opener,
            enumerator,
            encoder: Arc::default(),
        }
    }

    pub fn links(&self) -> UsbLinks {
        UsbLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
        }
    }

    pub fn driver_of(&self, saved_id: &str) -> DesUsbDriver {
        let (model, links, encoder) = (self.model, self.links(), self.encoder.clone());
        match self.lian_li {
            true => lianli::driver(model, saved_id, links, encoder),
            false => turing_usb::driver(model, saved_id, links, encoder),
        }
    }

    pub fn driver(&self) -> DesUsbDriver {
        self.driver_of(SAVED_ID)
    }

    pub fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.clock, &self.stop)
    }

    /// Commands of a whole handshake.
    pub fn handshake_length(&self) -> usize {
        if self.lian_li { 10 } else { 5 }
    }

    /// Answers the handshake and opens at brightness 50.
    pub fn open(&self) -> Result<Box<dyn PanelSession>, PanelError> {
        for _ in 0..self.handshake_length() {
            answer(&self.panel, Some(&level(0)));
        }
        self.driver().open(saved(50), self.context())
    }
}

/// A red premultiplied frame, as `PanelDrawTask.RenderSK` gives it.
pub fn red(width: u32, height: u32) -> Arc<Frame> {
    let data = [0, 0, 255, 255].repeat((width * height) as usize);
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}
