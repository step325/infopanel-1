//! A list of devices set by the test.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use super::{FakeClock, lock};
use crate::{DeviceEnumerator, DeviceInfo, Timeout, TransportError, TransportKind};

#[derive(Debug, Default)]
struct Listing {
    devices: Vec<DeviceInfo>,
    orphans: Vec<DeviceInfo>,
    faults: VecDeque<TransportError>,
    count: usize,
    clock: Option<FakeClock>,
}

/// A [`DeviceEnumerator`] over a list the test changes. Clones share it.
#[derive(Debug, Clone, Default)]
pub struct FakeEnumerator {
    listing: Arc<Mutex<Listing>>,
}

impl FakeEnumerator {
    /// No device connected.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An enumerator whose timeouts take their time on `clock`.
    #[must_use]
    pub fn with_clock(clock: FakeClock) -> Self {
        let enumerator = Self::new();
        lock(&enumerator.listing).clock = Some(clock);
        enumerator
    }

    /// Replaces the connected devices.
    pub fn set_devices(&self, devices: Vec<DeviceInfo>) {
        lock(&self.listing).devices = devices;
    }

    /// Replaces the devices with no usable USB driver.
    pub fn set_without_usb_driver(&self, devices: Vec<DeviceInfo>) {
        lock(&self.listing).orphans = devices;
    }

    /// Makes the next listing fail.
    pub fn fail_next(&self, error: TransportError) {
        lock(&self.listing).faults.push_back(error);
    }

    /// How many times the devices have been listed.
    #[must_use]
    pub fn listings(&self) -> usize {
        lock(&self.listing).count
    }
}

impl DeviceEnumerator for FakeEnumerator {
    fn devices(
        &mut self,
        kind: TransportKind,
        timeout: Timeout,
    ) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut listing = lock(&self.listing);
        listing.count += 1;
        if let Some(error) = listing.faults.pop_front() {
            if let (TransportError::Timeout { .. }, Some(clock)) = (&error, &listing.clock) {
                clock.advance(timeout.as_duration());
            }
            return Err(error);
        }
        let devices = listing.devices.iter().filter(|d| d.kind == kind);
        Ok(devices.cloned().collect())
    }

    fn without_usb_driver(&mut self, _timeout: Timeout) -> Result<Vec<DeviceInfo>, TransportError> {
        Ok(lock(&self.listing).orphans.clone())
    }
}
