//! A fake BeadaPanel on the fake USB, and its journal in the form of
//! `tools/oracle/beada`.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]
#![allow(dead_code, reason = "each test file uses its own part")]

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::beada::{BeadaDriver, BeadaLinks, ProbeCache, USB_ID};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};
use ip_transport::{
    DeviceInfo, FakeClock, FakeDevice, FakeEnumerator, FakeOpener, Operation, StopSignal,
    TransportError, TransportKind,
};

pub const SAVED_ID: &str = r"USB\VID_4E58&PID_1001\ABC123";

/// A reply to `GetPanelInfo`, laid out as in the oracle.
pub fn reply(model: u8, platform: u8, version: u8, size: (u16, u16), serial: &str) -> Vec<u8> {
    let mut data = vec![0; 100];
    data[..11].copy_from_slice(b"STATUS-LINK");
    data[11..13].copy_from_slice(&[1, 1]);
    data[20..26].copy_from_slice(&[2, 3, version, 1, platform, model]);
    data[26..26 + serial.len()].copy_from_slice(serial.as_bytes());
    data[90..92].copy_from_slice(&size.0.to_le_bytes());
    data[92..94].copy_from_slice(&size.1.to_le_bytes());
    data
}

/// Model 6 in write-through mode.
pub fn model_6() -> Vec<u8> {
    reply(2, 1, 2, (100, 200), "ABC123")
}

/// Model 5 with the old protocol, not write-through, 64x32.
pub fn legacy() -> Vec<u8> {
    reply(0, 0, 1, (64, 32), "ABC123")
}

/// Silence on both drained endpoints, then the answer: one query of the panel.
pub fn queue_query(panel: &FakeDevice, reply: &[u8]) {
    for _ in 0..2 {
        panel.push_read_error(TransportError::Timeout { transferred: 0 });
    }
    panel.push_read(reply);
}

pub fn listed(path: &str, instance_id: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Bulk, instance_id, path);
    info.usb_id = Some(USB_ID);
    info
}

pub struct Bench {
    pub clock: FakeClock,
    pub stop: StopSignal,
    pub panel: FakeDevice,
    pub opener: FakeOpener,
    pub enumerator: FakeEnumerator,
    pub probes: ProbeCache,
}

impl Bench {
    /// One panel listed, nothing queued.
    pub fn new() -> Self {
        let clock = FakeClock::new();
        let panel = FakeDevice::with_clock(clock.clone());
        let opener = FakeOpener::with_clock(clock.clone());
        opener.set_device("usb-1", panel.clone());
        let enumerator = FakeEnumerator::new();
        enumerator.set_devices(vec![listed("usb-1", SAVED_ID)]);
        Self {
            clock,
            stop: StopSignal::new(),
            panel,
            opener,
            enumerator,
            probes: ProbeCache::default(),
        }
    }

    pub fn links(&self) -> BeadaLinks {
        BeadaLinks {
            enumerator: Box::new(self.enumerator.clone()),
            opener: Box::new(self.opener.clone()),
            probes: self.probes.clone(),
        }
    }

    pub fn driver(&self) -> BeadaDriver {
        BeadaDriver::new(SAVED_ID, self.links())
    }

    pub fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.clock, &self.stop)
    }

    /// Queues the two queries of an opening and opens at full brightness.
    pub fn open(&self, reply: &[u8]) -> Result<Box<dyn PanelSession>, PanelError> {
        queue_query(&self.panel, reply);
        queue_query(&self.panel, reply);
        self.driver().open(PanelSettings::default(), self.context())
    }
}

/// An RGB565 frame of one colour, low byte first.
pub fn solid(width: u32, height: u32, pair: [u8; 2]) -> Arc<Frame> {
    let data = pair.repeat((width * height) as usize);
    let (format, alpha) = (PixelFormat::Rgb565Le, AlphaType::Opaque);
    Arc::new(Frame::new(width, height, format, alpha, data).unwrap())
}

/// A message whole, a picture as its length and repeated pair.
fn describe(data: &[u8]) -> String {
    if data.len() <= 270 {
        return data.iter().map(|byte| format!("{byte:02x}")).collect();
    }
    let uniform = data.chunks(2).all(|pair| pair == &data[..2]);
    match uniform {
        true => format!("frame {} {:02x}{:02x}", data.len(), data[0], data[1]),
        false => format!("frame {} mixed", data.len()),
    }
}

/// Every bulk write as `W endpoint timeout data`.
pub fn writes(panel: &FakeDevice) -> Vec<String> {
    let records = panel.records().into_iter();
    records
        .filter_map(|record| {
            let Operation::BulkWrite { endpoint, data } = record.operation else {
                return None;
            };
            let millis = record.timeout?.as_millis();
            let endpoint = endpoint.address();
            Some(format!("W {endpoint:02x} {millis} {}", describe(&data)))
        })
        .collect()
}
