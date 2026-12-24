//! The HID interface: one exchange is `SetFeature` then `GetFeature`, even when
//! the reply is not looked at (`MSD:268-287`).

use std::time::Duration;

use ip_transport::{Clock, HidTransport, ReportId, Timeout, TransportError};

use super::Ms9132Kind;
use super::tables::{Report, delay};

pub(super) const HID_TIMEOUT: Timeout = Timeout::from_millis(1000);

/// The five bytes of data of a reply, after the opcode and the address.
pub(super) type Data = [u8; 5];

pub(super) struct Control {
    pub hid: Box<dyn HidTransport>,
}

impl Control {
    /// Writes a report, without reading a reply.
    pub fn set(&mut self, report: &Report, timeout: Timeout) -> Result<(), TransportError> {
        self.hid.set_feature(ReportId::Unnumbered, report, timeout)
    }

    /// Writes a report and reads its reply, without any wait.
    pub fn exchange(&mut self, report: &Report, timeout: Timeout) -> Result<Data, TransportError> {
        self.set(report, timeout)?;
        self.reply(timeout)
    }

    /// Reads the reply to the report written last.
    pub fn reply(&mut self, timeout: Timeout) -> Result<Data, TransportError> {
        let mut reply = [0; 8];
        self.hid
            .get_feature(ReportId::Unnumbered, &mut reply, timeout)?;
        let [_, _, _, data @ ..] = reply;
        Ok(data)
    }

    /// An exchange followed by the wait the chip needs after this report.
    pub fn run(
        &mut self,
        kind: Ms9132Kind,
        report: &Report,
        clock: &dyn Clock,
    ) -> Result<Data, TransportError> {
        let data = self.exchange(report, HID_TIMEOUT)?;
        clock.sleep(Duration::from_millis(delay(kind, report)));
        Ok(data)
    }
}
