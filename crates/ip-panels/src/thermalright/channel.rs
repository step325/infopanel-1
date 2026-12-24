//! The open device of one panel and the way a picture leaves on it.

use std::time::Duration;

use ip_transport::{BulkTransport, HidTransport, OutEndpoint, ReportId, Timeout, TransportError};

use super::ali_link::AliLink;
use super::ly_link::LyLink;
use super::scsi_link::ScsiLink;
use super::{Pixels, ThermalrightModel, chizhu_packet, trofeo_message};
use crate::message::send_message;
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
    Ly(LyLink),
    Ali(AliLink),
    Scsi(ScsiLink),
}

/// One transfer of header and picture (`TDT:851-876`).
fn send_chizhu(
    bulk: &mut dyn BulkTransport,
    out: OutEndpoint,
    packet: &[u8],
    context: RunContext<'_>,
) -> Result<(), PanelError> {
    send_message(&[packet], BULK_TIMEOUT, context, |data, timeout| {
        bulk.write(out, data, timeout)
    })?;
    // A transfer of whole packets ends with an empty one. The picture has
    // arrived by then: as the C# (`TDT:866-867`), a failure to send it is
    // nothing, unless the panel is gone.
    if packet.len().is_multiple_of(PACKET)
        && let Err(TransportError::Disconnected) = bulk.write_zlp(out, BULK_TIMEOUT)
    {
        return Err(TransportError::Disconnected.into());
    }
    Ok(())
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
    /// Sends the bytes of one picture and waits as the protocol wants; the LY,
    /// ALi and SCSI panels are not waited for.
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
            Self::Ly(link) => return link.send(data, context),
            Self::Ali(link) => return link.send(data, context),
            Self::Scsi(link) => return link.send(data, context),
        };
        context.clock.sleep(pause);
        Ok(())
    }
}
