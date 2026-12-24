//! The open HID interface of one panel: commands, pictures and goodbye.

use std::time::Duration;

use ip_transport::{Clock, HidTransport, ReportId, Timeout, TransportError};

use super::command::{REPORT, accepted};
use super::{command_packet, jpeg_packets};
use crate::message::send_message;
use crate::{ExitBudget, PanelError, RunContext};

const WRITE: Timeout = Timeout::from_millis(5000);
const READ: Timeout = Timeout::from_millis(2000);
/// From a command to the reading of its reply.
const REPLY_WAIT: Duration = Duration::from_millis(50);
/// `SeqNumber` of the first command of an opening.
const FIRST_NUMBER: u32 = 100;
const DISPLAY: &str = "POST realtimeDisplay 1";

pub(super) struct Port {
    hid: Box<dyn HidTransport>,
    number: u32,
    /// The first failure of a write: nothing more is written.
    broken: Option<PanelError>,
}

impl Port {
    pub(super) fn new(hid: Box<dyn HidTransport>) -> Self {
        Self {
            hid,
            number: FIRST_NUMBER,
            broken: None,
        }
    }

    /// The next command report, dated by `clock`.
    fn packet(&mut self, command: &str, body: Option<&str>, clock: &dyn Clock) -> Vec<u8> {
        let number = self.number;
        self.number += 1;
        command_packet(command, number, clock.wall_time().unix_millis, body)
    }

    /// Writes the reports of one message.
    fn write(&mut self, message: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        if let Some(error) = &self.broken {
            return Err(error.clone());
        }
        let reports: Vec<&[u8]> = message.chunks(REPORT).collect();
        let sent = send_message(&reports, WRITE, context, |report, timeout| {
            self.hid.write_report(ReportId::Unnumbered, report, timeout)
        });
        self.broken = sent.clone().err();
        sent
    }

    /// The reply to the last command, within `timeout`.
    fn reply_accepted(&mut self, timeout: Timeout) -> Result<bool, TransportError> {
        let mut reply = [0; REPORT];
        match self.hid.read_report(&mut reply, timeout) {
            Ok(report) => Ok(accepted(&reply[..report.len.min(REPORT)])),
            Err(TransportError::Disconnected) => Err(TransportError::Disconnected),
            Err(_) => Ok(false),
        }
    }

    fn command(
        &mut self,
        command: &str,
        body: Option<&str>,
        refused: &'static str,
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let packet = self.packet(command, body, context.clock);
        self.write(&packet, context)?;
        context.clock.sleep(REPLY_WAIT);
        match self.reply_accepted(READ)? {
            true => Ok(()),
            false => Err(PanelError::Handshake(refused)),
        }
    }

    /// `conn`, then the realtime display on (`ThermaltakeHidDevice.cs:83-100`).
    pub(super) fn handshake(&mut self, context: RunContext<'_>) -> Result<(), PanelError> {
        let refused = "conn was not accepted";
        self.command("POST conn 1", None, refused, context)?;
        let refused = "realtimeDisplay was not accepted";
        self.command(DISPLAY, Some(r#"{"enable":true}"#), refused, context)
    }

    pub(super) fn picture(
        &mut self,
        jpeg: &[u8],
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let message = jpeg_packets(jpeg)?;
        self.write(&message, context)
    }

    /// Turns the realtime display off, which puts the panel to standby, within
    /// what is left of `budget`. Nothing after a failed write. The reply is
    /// waited for and not looked at.
    pub(super) fn goodbye(&mut self, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        if self.broken.is_some() {
            return Ok(());
        }
        let Some(timeout) = budget.timeout(WRITE) else {
            return Ok(());
        };
        let clock = budget.clock();
        let packet = self.packet(DISPLAY, Some(r#"{"enable":false}"#), clock);
        self.hid
            .write_report(ReportId::Unnumbered, &packet, timeout)?;
        clock.sleep(REPLY_WAIT);
        if let Some(timeout) = budget.timeout(READ) {
            self.reply_accepted(timeout)?;
        }
        Ok(())
    }
}
