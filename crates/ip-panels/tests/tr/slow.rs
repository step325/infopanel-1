//! A panel where every write takes time, for the stop and its ceiling.

use std::time::Duration;

use ip_transport::{
    BulkRead, BulkTransport, BulkWrite, ControlRequest, DeviceInfo, DeviceOpener, Endpoint,
    EndpointInfo, FakeClock, FakeOpener, HidTransport, InEndpoint, InputReport, OutEndpoint,
    ReportId, ReportLengths, ScsiTransport, SerialSettings, SerialTransport, Timeout,
    TransportError,
};

pub struct SlowOpener {
    pub inner: FakeOpener,
    pub clock: FakeClock,
    /// Time of every write; past its deadline a write fails, nothing moved.
    pub per_write: Duration,
}

struct Slow<T: ?Sized> {
    clock: FakeClock,
    per_write: Duration,
    inner: Box<T>,
}

impl<T: ?Sized> Slow<T> {
    fn write_taking(
        &mut self,
        timeout: Timeout,
        write: impl FnOnce(&mut T) -> Result<(), TransportError>,
    ) -> Result<(), TransportError> {
        if self.per_write > timeout.as_duration() {
            self.clock.advance(timeout.as_duration());
            return Err(TransportError::Timeout { transferred: 0 });
        }
        write(&mut self.inner)?;
        self.clock.advance(self.per_write);
        Ok(())
    }
}

impl HidTransport for Slow<dyn HidTransport> {
    fn report_lengths(&self) -> ReportLengths {
        self.inner.report_lengths()
    }

    fn write_report(
        &mut self,
        id: ReportId,
        data: &[u8],
        t: Timeout,
    ) -> Result<(), TransportError> {
        self.write_taking(t, |inner| inner.write_report(id, data, t))
    }

    fn read_report(&mut self, buf: &mut [u8], t: Timeout) -> Result<InputReport, TransportError> {
        self.inner.read_report(buf, t)
    }

    fn set_feature(&mut self, id: ReportId, data: &[u8], t: Timeout) -> Result<(), TransportError> {
        self.inner.set_feature(id, data, t)
    }

    fn get_feature(
        &mut self,
        id: ReportId,
        buf: &mut [u8],
        t: Timeout,
    ) -> Result<usize, TransportError> {
        self.inner.get_feature(id, buf, t)
    }
}

impl BulkTransport for Slow<dyn BulkTransport> {
    fn endpoints(&self) -> Vec<EndpointInfo> {
        self.inner.endpoints()
    }

    fn write(&mut self, to: OutEndpoint, data: &[u8], t: Timeout) -> Result<(), TransportError> {
        self.write_taking(t, |inner| inner.write(to, data, t))
    }

    fn write_zlp(&mut self, to: OutEndpoint, t: Timeout) -> Result<(), TransportError> {
        self.write_taking(t, |inner| inner.write_zlp(to, t))
    }

    fn read(
        &mut self,
        at: InEndpoint,
        buf: &mut [u8],
        t: Timeout,
    ) -> Result<usize, TransportError> {
        self.inner.read(at, buf, t)
    }

    fn control_in(
        &mut self,
        request: ControlRequest,
        buf: &mut [u8],
        t: Timeout,
    ) -> Result<usize, TransportError> {
        self.inner.control_in(request, buf, t)
    }

    fn control_out(
        &mut self,
        request: ControlRequest,
        data: &[u8],
        t: Timeout,
    ) -> Result<(), TransportError> {
        self.inner.control_out(request, data, t)
    }

    fn clear_halt(&mut self, endpoint: Endpoint, t: Timeout) -> Result<(), TransportError> {
        self.inner.clear_halt(endpoint, t)
    }

    fn write_with_pending_read(
        &mut self,
        write: BulkWrite<'_>,
        read: BulkRead<'_>,
    ) -> Result<Result<usize, TransportError>, TransportError> {
        self.inner.write_with_pending_read(write, read)
    }
}

impl DeviceOpener for SlowOpener {
    fn open_bulk(
        &mut self,
        info: &DeviceInfo,
        interface: u8,
        timeout: Timeout,
    ) -> Result<Box<dyn BulkTransport>, TransportError> {
        Ok(Box::new(Slow {
            inner: self.inner.open_bulk(info, interface, timeout)?,
            clock: self.clock.clone(),
            per_write: self.per_write,
        }))
    }

    fn open_hid(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn HidTransport>, TransportError> {
        Ok(Box::new(Slow {
            inner: self.inner.open_hid(info, timeout)?,
            clock: self.clock.clone(),
            per_write: self.per_write,
        }))
    }

    fn open_serial(
        &mut self,
        info: &DeviceInfo,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<Box<dyn SerialTransport>, TransportError> {
        self.inner.open_serial(info, settings, timeout)
    }

    fn open_scsi(
        &mut self,
        info: &DeviceInfo,
        timeout: Timeout,
    ) -> Result<Box<dyn ScsiTransport>, TransportError> {
        self.inner.open_scsi(info, timeout)
    }
}
