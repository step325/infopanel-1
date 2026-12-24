//! A serial Turing panel on the fake port, and its journal in the form of
//! `tools/oracle/turing-serial`.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

mod journal;
mod oracle;
mod slow;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::turing_serial::{SerialDebts, SerialLinks, TuringSerialDriver, TuringSerialModel};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener, StopSignal, TransportError,
    TransportKind,
};

pub use journal::{journal, writes};
pub use oracle::{Scenario, Turn, picture};
pub use slow::Speed;

pub const SAVED_ID: &str = r"USB\VID_1D6B&PID_0106\20080411";
pub const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };

pub fn listed(path: &str, instance_id: &str, model: TuringSerialModel) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Serial, instance_id, path);
    info.usb_id = Some(model.usb_id());
    info
}

pub struct Bench {
    pub model: TuringSerialModel,
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub port: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub debts: SerialDebts,
}

impl Bench {
    /// One panel of `model` on COM3, nothing queued.
    pub fn new(model: TuringSerialModel) -> Self {
        let clock = FakeClock::new();
        let port = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device("COM3", port.clone());
        let enumerator = FakeEnumerator::new();
        enumerator.set_devices(vec![listed("COM3", SAVED_ID, model)]);
        Self {
            model,
            clock,
            stop: StopSignal::new(),
            port,
            opener,
            enumerator,
            debts: SerialDebts::default(),
        }
    }

    pub fn links(&self) -> SerialLinks {
        SerialLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
            debts: self.debts.clone(),
        }
    }

    pub fn driver(&self) -> TuringSerialDriver {
        TuringSerialDriver::new(self.model, SAVED_ID, "COM3", self.links())
    }

    pub fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.clock, &self.stop)
    }

    /// Queues the greeting of the panel and opens at full brightness.
    pub fn open(&self) -> Box<dyn PanelSession> {
        self.greet(greeting(self.model));
        self.driver()
            .open(PanelSettings::default(), self.context())
            .ok()
            .unwrap()
    }

    /// Queues one greeting; a panel of revision A says nothing.
    pub fn greet(&self, hello: &str) {
        if self.model != TuringSerialModel::Turing35 {
            let mut bytes = hello.as_bytes().to_vec();
            bytes.push(0);
            self.port.push_read(&bytes);
        }
    }

    /// A driver over a port where every read takes a tenth of a second.
    pub fn slow_driver(&self) -> TuringSerialDriver {
        self.driver_at(Speed {
            read: Duration::from_millis(100),
            writes: None,
        })
    }

    /// A driver over a port of the given speed.
    pub fn driver_at(&self, speed: Speed) -> TuringSerialDriver {
        let mut links = self.links();
        let (opener, clock) = (self.opener.clone(), self.clock.clone());
        links.opener = Box::new(slow::SlowOpener::new(opener, clock, speed));
        TuringSerialDriver::new(self.model, SAVED_ID, "COM3", links)
    }

    /// Opens through the slow port, the greeting arriving whole.
    pub fn open_slow(&self, hello: &str) -> Box<dyn PanelSession> {
        self.greet(hello);
        self.open_with(self.slow_driver()).ok().unwrap()
    }

    pub fn open_with(
        &self,
        mut driver: TuringSerialDriver,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        driver.open(PanelSettings::default(), self.context())
    }
}

/// The zeros at the start of the writes, and the first write that is not.
pub fn filler(writes: &[Vec<u8>]) -> (usize, &[u8]) {
    let zeros = writes.iter().take_while(|w| w.iter().all(|&b| b == 0));
    let (count, length) = zeros.fold((0, 0), |(n, sum), w| (n + 1, sum + w.len()));
    (length, &writes[count])
}

/// What a panel of each model answers to the greeting.
pub fn greeting(model: TuringSerialModel) -> &'static str {
    match model {
        TuringSerialModel::Turing35 => "",
        TuringSerialModel::Rev5Inch => "chs_5inch.dev1_rom1.87",
        TuringSerialModel::Rev8Inch => "chs_88inch.dev1_rom1.88",
        TuringSerialModel::Rev2Inch => "chs_21inch.dev1_rom1.00",
    }
}

/// A black premultiplied BGRA frame with one byte of one pixel set.
pub fn black(width: u32, height: u32) -> Arc<Frame> {
    let data = [0, 0, 0, 255].repeat((width * height) as usize);
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}
