//! Opening fake devices.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{FakeClock, FakeDevice, lock};
use crate::{
    BulkTransport, Clock, DeviceInfo, DeviceOpener, HidTransport, ScsiTransport, SerialSettings,
    SerialTransport, Timeout, TransportError, TransportKind,
};

/// One attempt to open a device, whether or not it succeeded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    /// Instant on the fake clock; zero without one.
    pub at: Duration,
    /// Channel asked for.
    pub kind: TransportKind,
    /// [`DeviceInfo::path`] of the device.
    pub path: String,
    /// USB interface, for bulk.
    pub interface: Option<u8>,
    /// Port settings, for serial.
    pub settings: Option<SerialSettings>,
    /// Deadline the driver gave.
    pub timeout: Timeout,
}

#[derive(Debug, Default)]
struct Bench {
    devices: HashMap<String, FakeDevice>,
    faults: VecDeque<TransportError>,
    openings: Vec<Opening>,
    clock: Option<FakeClock>,
}

/// A [`DeviceOpener`] over the fake devices of a test, by path. Clones share it.
#[derive(Debug, Clone, Default)]
pub struct FakeOpener {
    bench: Arc<Mutex<Bench>>,
}

impl FakeOpener {
    /// No device to open: every path is disconnected.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An opener that dates the attempts on `clock`, where its timeouts take
    /// their time.
    #[must_use]
    pub fn with_clock(clock: FakeClock) -> Self {
        let opener = Self::new();
        lock(&opener.bench).clock = Some(clock);
        opener
    }

    /// Makes `device` answer at `path`, whatever the channel.
    pub fn set_device(&self, path: &str, device: FakeDevice) {
        lock(&self.bench).devices.insert(path.to_owned(), device);
    }

    /// Makes the next opening fail.
    pub fn fail_next(&self, error: TransportError) {
        lock(&self.bench).faults.push_back(error);
    }

    /// The attempts so far.
    #[must_use]
    pub fn openings(&self) -> Vec<Opening> {
        lock(&self.bench).openings.clone()
    }

    fn open(&self, info: &DeviceInfo, mut opening: Opening) -> Result<FakeDevice, TransportError> {
        let mut bench = lock(&self.bench);
        opening.at = bench.clock.as_ref().map(Clock::now).unwrap_or_default();
        let (kind, timeout) = (opening.kind, opening.timeout);
        bench.openings.push(opening);
        if let Some(error) = bench.faults.pop_front() {
            if let (TransportError::Timeout { .. }, Some(clock)) = (&error, &bench.clock) {
                clock.advance(timeout.as_duration());
            }
            return Err(error);
        }
        let device = bench.devices.get(&info.path);
        let device = device.ok_or(TransportError::Disconnected)?;
        device.open_channel(kind, timeout)
    }
}

/// The record of an attempt, before it is dated.
fn attempt(kind: TransportKind, info: &DeviceInfo, timeout: Timeout) -> Opening {
    Opening {
        at: Duration::ZERO,
        kind,
        path: info.path.clone(),
        interface: None,
        settings: None,
        timeout,
    }
}

impl DeviceOpener for FakeOpener {
    fn open_bulk(
        &mut self,
        info: &DeviceInfo,
        interface: u8,
        timeout: Timeout,
    ) -> Result<Box<dyn BulkTransport>, TransportError> {
        let mut opening = attempt(TransportKind::Bulk, info, timeout);
        opening.interface = Some(interface);
        Ok(Box::new(self.open(info, opening)?))
    }

    fn open_hid(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn HidTransport>, TransportError> {
        let opening = attempt(TransportKind::Hid, info, timeout);
        Ok(Box::new(self.open(info, opening)?))
    }

    fn open_serial(
        &mut self,
        info: &DeviceInfo,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<Box<dyn SerialTransport>, TransportError> {
        let mut opening = attempt(TransportKind::Serial, info, timeout);
        opening.settings = Some(*settings);
        Ok(Box::new(self.open(info, opening)?))
    }

    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError> {
        let opening = attempt(TransportKind::Scsi, info, timeout);
        Ok(Box::new(self.open(info, opening)?))
    }
}
