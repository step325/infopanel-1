//! A port where every read takes time, for the limits over a whole answer, or
//! where writes go out at a given speed, for the stop of a slow panel.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_transport::{
    BulkTransport, DeviceInfo, DeviceOpener, FakeClock, FakeOpener, HidTransport, ScsiTransport,
    SerialSettings, SerialTransport, Timeout, TransportError,
};

/// How fast a port is.
#[derive(Clone, Copy, Default)]
pub struct Speed {
    /// Time of every read.
    pub read: Duration,
    /// Bytes a second of the writes, the first `after` bytes going at `rate`
    /// and the others at `then`; no time at all if none.
    pub writes: Option<Writes>,
}

#[derive(Clone, Copy)]
pub struct Writes {
    pub rate: u64,
    pub after: usize,
    pub then: u64,
}

impl Speed {
    pub fn writes_at(rate: u64) -> Self {
        Self::slowing(rate, usize::MAX, rate)
    }

    pub fn slowing(rate: u64, after: usize, then: u64) -> Self {
        Self {
            read: Duration::ZERO,
            writes: Some(Writes { rate, after, then }),
        }
    }
}

/// When each write started and ended, and its bytes.
pub type Log = Arc<Mutex<Vec<(Duration, Duration, Vec<u8>)>>>;

pub struct SlowOpener {
    inner: FakeOpener,
    clock: FakeClock,
    speed: Speed,
    log: Log,
}

impl SlowOpener {
    pub fn new(inner: FakeOpener, clock: FakeClock, speed: Speed) -> Self {
        let log = Log::default();
        Self {
            inner,
            clock,
            speed,
            log,
        }
    }

    /// The writes of every port opened from here on.
    pub fn log(&self) -> Log {
        self.log.clone()
    }
}

struct SlowPort {
    inner: Box<dyn SerialTransport>,
    clock: FakeClock,
    speed: Speed,
    written: usize,
    log: Log,
}

impl SerialTransport for SlowPort {
    fn configure(&mut self, settings: &SerialSettings, t: Timeout) -> Result<(), TransportError> {
        self.inner.configure(settings, t)
    }

    fn send(&mut self, data: &[u8], t: Timeout) -> Result<(), TransportError> {
        let Some(writes) = self.speed.writes else {
            return self.inner.send(data, t);
        };
        let fast = self.written < writes.after;
        let rate = if fast { writes.rate } else { writes.then };
        let needed = Duration::from_micros(data.len() as u64 * 1_000_000 / rate);
        // Past its deadline a write takes it whole and moves nothing.
        if needed > t.as_duration() {
            self.clock.advance(t.as_duration());
            return Err(TransportError::Timeout { transferred: 0 });
        }
        self.inner.send(data, t)?;
        self.written += data.len();
        let started = ip_transport::Clock::now(&self.clock);
        self.clock.advance(needed);
        let ended = ip_transport::Clock::now(&self.clock);
        let mut log = self.log.lock().unwrap_or_else(|held| held.into_inner());
        log.push((started, ended, data.to_vec()));
        Ok(())
    }

    fn receive(&mut self, buffer: &mut [u8], t: Timeout) -> Result<usize, TransportError> {
        let read = self.inner.receive(buffer, t)?;
        self.clock.advance(self.speed.read);
        Ok(read)
    }

    fn bytes_available(&mut self, t: Timeout) -> Result<usize, TransportError> {
        self.inner.bytes_available(t)
    }

    fn discard_input(&mut self, t: Timeout) -> Result<(), TransportError> {
        self.inner.discard_input(t)
    }

    fn discard_output(&mut self, t: Timeout) -> Result<(), TransportError> {
        self.inner.discard_output(t)
    }
}

impl DeviceOpener for SlowOpener {
    fn open_bulk(
        &mut self,
        info: &DeviceInfo,
        interface: u8,
        timeout: Timeout,
    ) -> Result<Box<dyn BulkTransport>, TransportError> {
        self.inner.open_bulk(info, interface, timeout)
    }

    fn open_hid(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn HidTransport>, TransportError> {
        self.inner.open_hid(info, timeout)
    }

    fn open_serial(
        &mut self,
        info: &DeviceInfo,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<Box<dyn SerialTransport>, TransportError> {
        Ok(Box::new(SlowPort {
            inner: self.inner.open_serial(info, settings, timeout)?,
            clock: self.clock.clone(),
            speed: self.speed,
            written: 0,
            log: self.log.clone(),
        }))
    }

    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError> {
        self.inner.open_scsi(info, timeout)
    }
}
