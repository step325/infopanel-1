//! The open device of one panel and the way a picture leaves on it.

use std::time::Duration;

use ip_transport::{BulkTransport, HidTransport, OutEndpoint, ReportId, Timeout, TransportError};

use super::{Pixels, ThermalrightModel, chizhu_packet, trofeo_message};
use crate::message::{Owed, owed, under_way};
use crate::{PanelError, RunContext};

/// The number of the one report of a Trofeo, zero: the transport puts that byte
/// before the 512 of a report, as the C# does by hand.
pub(super) const REPORT: ReportId = ReportId::Unnumbered;
pub(super) const HID_TIMEOUT: Timeout = Timeout::from_millis(5000);
const BULK_TIMEOUT: Timeout = Timeout::from_millis(500);
const PACKET: usize = 512;
/// RGB565 reports between two pauses (`HID:231-235`).
const BURST: usize = 32;
const TICK: Duration = Duration::from_millis(1);
const AFTER_CHIZHU: Duration = Duration::from_millis(15);
const AFTER_RGB565: Duration = Duration::from_millis(20);

pub(super) enum Channel {
    ChiZhu {
        bulk: Box<dyn BulkTransport>,
        out: OutEndpoint,
    },
    Hid(Box<dyn HidTransport>),
    Switched {
        bulk: Box<dyn BulkTransport>,
        out: OutEndpoint,
        /// Kept open as long as the pictures go by bulk, as in the C#.
        _hid: Box<dyn HidTransport>,
    },
}

/// Sends `writes` as one message. A stop seen once it has begun does not cut it:
/// each write keeps its own deadline, and all of them have
/// [`crate::message::STOP_CEILING`]. Nothing may be written on the connection
/// after a failure.
pub(super) fn send_message(
    writes: &[&[u8]],
    timeout: Timeout,
    context: RunContext<'_>,
    mut write: impl FnMut(&[u8], Timeout) -> Result<(), TransportError>,
) -> Result<(), PanelError> {
    let mut sent = 0;
    let mut left: usize = writes.iter().map(|data| data.len()).sum();
    let mut stopped = None;
    for data in writes {
        let now = context.clock.now();
        if context.stop.is_stopped() {
            stopped.get_or_insert(now);
        }
        let deadline = match stopped.filter(|_| sent > 0) {
            Some(since) => under_way(timeout, since, now).ok_or(PanelError::Unfinished(left))?,
            None => timeout,
        };
        if let Err(error) = write(data, deadline) {
            return Err(match owed(&error, sent, left) {
                Owed::Cut(waited) => PanelError::Unfinished(waited),
                Owed::Unknown | Owed::Nothing => error.into(),
            });
        }
        sent += data.len();
        left -= data.len();
    }
    Ok(())
}

/// One transfer of header and picture (`TDT:851-876`).
fn send_chizhu(
    bulk: &mut dyn BulkTransport,
    out: OutEndpoint,
    packet: &[u8],
    context: RunContext<'_>,
) -> Result<(), PanelError> {
    let mut writes = vec![packet];
    // A transfer of whole packets ends with an empty one.
    if packet.len().is_multiple_of(PACKET) {
        writes.push(&[]);
    }
    send_message(&writes, BULK_TIMEOUT, context, |data, timeout| {
        match data.is_empty() {
            true => bulk.write_zlp(out, timeout),
            false => bulk.write(out, data, timeout),
        }
    })
}

/// One report for each packet; `paced` for the raw pictures, whose many
/// reports would overrun the panel.
fn send_reports(
    hid: &mut dyn HidTransport,
    message: &[u8],
    paced: bool,
    context: RunContext<'_>,
) -> Result<(), PanelError> {
    let reports: Vec<&[u8]> = message.chunks(PACKET).collect();
    let mut written = 0;
    send_message(&reports, HID_TIMEOUT, context, |report, timeout| {
        hid.write_report(REPORT, report, timeout)?;
        written += 1;
        if paced && written % BURST == 0 {
            context.clock.sleep(TICK);
        }
        Ok(())
    })
}

/// One transfer for each packet (`TDT:1213-1265`).
fn send_packets(
    bulk: &mut dyn BulkTransport,
    out: OutEndpoint,
    message: &[u8],
    context: RunContext<'_>,
) -> Result<(), PanelError> {
    let packets: Vec<&[u8]> = message.chunks(PACKET).collect();
    send_message(&packets, BULK_TIMEOUT, context, |packet, timeout| {
        bulk.write(out, packet, timeout)
    })
}

impl Channel {
    /// Sends the bytes of one picture and waits as the protocol wants.
    pub(super) fn send(
        &mut self,
        model: &ThermalrightModel,
        data: &[u8],
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let pause = match self {
            Self::ChiZhu { bulk, out } => {
                let packet = chizhu_packet(model, data);
                send_chizhu(bulk.as_mut(), *out, &packet, context)?;
                AFTER_CHIZHU
            }
            Self::Hid(hid) => {
                let raw = model.pixels != Pixels::Jpeg;
                let message = trofeo_message(model, data);
                send_reports(hid.as_mut(), &message, raw, context)?;
                if raw { AFTER_RGB565 } else { TICK }
            }
            Self::Switched { bulk, out, .. } => {
                let message = trofeo_message(model, data);
                send_packets(bulk.as_mut(), *out, &message, context)?;
                TICK
            }
        };
        context.clock.sleep(pause);
        Ok(())
    }
}
