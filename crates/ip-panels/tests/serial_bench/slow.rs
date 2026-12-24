//! A port where every read takes time, for the limits over a whole answer.

use std::time::Duration;

use ip_transport::{
    BulkTransport, DeviceInfo, DeviceOpener, FakeClock, FakeOpener, HidTransport, ScsiTransport,
    SerialSettings, SerialTransport, Timeout, TransportError,
};

const PER_READ: Duration = Duration::from_millis(100);

pub struct SlowOpener {
    inner: FakeOpener,
    clock: FakeClock,
}

impl SlowOpener {
    pub fn new(inner: FakeOpener, clock: FakeClock) -> Self {
        Self { inner, clock }
    }
}

struct SlowPort {
    inner: Box<dyn SerialTransport>,
    clock: FakeClock,
}

impl SerialTransport for SlowPort {
    fn configure(&mut self, settings: &SerialSettings, t: Timeout) -> Result<(), TransportError> {
        self.inner.configure(settings, t)
    }

    fn send(&mut self, data: &[u8], t: Timeout) -> Result<(), TransportError> {
        self.inner.send(data, t)
    }

    fn receive(&mut self, buffer: &mut [u8], t: Timeout) -> Result<usize, TransportError> {
        let read = self.inner.receive(buffer, t)?;
        self.clock.advance(PER_READ);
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
        let inner = self.inner.open_serial(info, settings, timeout)?;
        let clock = self.clock.clone();
        Ok(Box::new(SlowPort { inner, clock }))
    }

    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError> {
        self.inner.open_scsi(info, timeout)
    }
}
