//! An open LY or LY1 panel: init, pictures and acknowledgements.

use std::time::Duration;

use ip_transport::{
    BulkRead, BulkTransport, BulkWrite, Endpoint, InEndpoint, OutEndpoint, Timeout, TransportError,
};

use super::channel::Channel;
use super::chizhu_link::{OPEN_TIMEOUT, endpoints};
use super::ly_variant::identify;
use super::opened::{Opened, Shape, pause, settle};
use super::{
    LyChip, MAX_LY_JPEG_BYTES, ThermalrightConfig, ThermalrightLinks, ThermalrightModel, ly_init,
    ly_message,
};
use crate::message::{failed_write, send_message};
use crate::{PanelError, RunContext};

const INIT_WRITE: Timeout = Timeout::from_millis(5000);
const INIT_READ: Timeout = Timeout::from_millis(10_000);
const PICTURE: Timeout = Timeout::from_millis(1000);
/// Deadline of the one transfer of the Linux port.
const WHOLE_PICTURE: Timeout = Timeout::from_millis(2000);
const ACKNOWLEDGEMENT: Timeout = Timeout::from_millis(500);
/// Bytes of each write of an LY picture.
const TRANSFER: usize = 4096;
const BEFORE_INIT: Duration = Duration::from_millis(50);
/// From the init to the reading of its answer.
const AFTER_INIT: Duration = Duration::from_millis(200);
/// Missing acknowledgements in a row that end the session.
const MOST_MISSED: u32 = 5;

pub(super) struct LyLink {
    bulk: Box<dyn BulkTransport>,
    out: OutEndpoint,
    into: InEndpoint,
    chip: LyChip,
    whole: bool,
    missed: u32,
}

impl LyLink {
    /// The answer to the init, if any; the read is posted with the write.
    fn introduce(&mut self, context: RunContext<'_>) -> Result<Option<Vec<u8>>, PanelError> {
        let init = ly_init(self.chip);
        let mut buffer = vec![0; self.chip.answer_length()];
        let started = context.clock.now();
        let write = BulkWrite {
            endpoint: self.out,
            data: &init,
            timeout: INIT_WRITE,
        };
        let read = BulkRead {
            endpoint: self.into,
            buffer: &mut buffer,
            timeout: INIT_READ,
            lead: Duration::ZERO,
        };
        let read = self.bulk.write_with_pending_read(write, read);
        let read = read.map_err(|error| failed_write(error, 0, init.len()))?;
        let spent = context.clock.now().saturating_sub(started);
        if let Some(rest) = AFTER_INIT.checked_sub(spent) {
            pause(rest, context)?;
        }
        match read {
            Ok(0) => Ok(None),
            Ok(length) => Ok(Some(buffer[..length.min(buffer.len())].to_vec())),
            Err(TransportError::Disconnected) => Err(TransportError::Disconnected.into()),
            Err(_) => Ok(None),
        }
    }

    /// Anything that arrives will do (`TDT:1195-1205`).
    fn acknowledged(&mut self) -> Result<(), PanelError> {
        let mut buffer = vec![0; self.chip.answer_length()];
        match self.bulk.read(self.into, &mut buffer, ACKNOWLEDGEMENT) {
            Ok(length) if length > 0 => self.missed = 0,
            Err(TransportError::Disconnected) => {
                return Err(TransportError::Disconnected.into());
            }
            Ok(_) | Err(_) => self.missed += 1,
        }
        match self.missed < MOST_MISSED {
            true => Ok(()),
            false => Err(PanelError::Unacknowledged(self.missed)),
        }
    }

    pub(super) fn send(&mut self, data: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        let message = ly_message(self.chip, data);
        // The C# writes what an LY1 transfer left; here that is a failure.
        let (size, timeout) = match (self.chip, self.whole) {
            (LyChip::Ly, false) => (TRANSFER, PICTURE),
            (LyChip::Ly, true) => (message.len(), WHOLE_PICTURE),
            (LyChip::Ly1, _) => (message.len(), PICTURE),
        };
        let writes: Vec<&[u8]> = message.chunks(size.max(1)).collect();
        send_message(&writes, timeout, context, |data, timeout| {
            self.bulk.write(self.out, data, timeout)
        })?;
        self.acknowledged()
    }
}

pub(super) fn open(
    links: &mut ThermalrightLinks,
    config: &ThermalrightConfig,
    (chip, saved, whole): (LyChip, &'static ThermalrightModel, bool),
    reached: &mut bool,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let (device, claim) = links.bulk(chip.usb_id(), &config.device_id)?;
    let mut bulk = links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?;
    *reached = true;
    let (out, into) = endpoints(bulk.as_ref());
    match chip {
        // TRCC resets nothing: some units then flicker for good (`TDT:972`).
        LyChip::Ly => pause(BEFORE_INIT, context)?,
        LyChip::Ly1 => {
            // As the C#, which does not look at the outcome.
            let _ = bulk.clear_halt(Endpoint::Out(out), OPEN_TIMEOUT);
            let _ = bulk.clear_halt(Endpoint::In(into), OPEN_TIMEOUT);
        }
    }
    let mut link = LyLink {
        bulk,
        out,
        into,
        chip,
        whole,
        missed: 0,
    };
    let reply = link.introduce(context)?;
    let (identity, (width, height), crop) = identify(chip, reply.as_deref(), saved);
    settle(context)?;
    let shape = Shape {
        width,
        height,
        limit: MAX_LY_JPEG_BYTES,
        crop,
    };
    Ok(Opened {
        channel: Channel::Ly(link),
        identity,
        shape,
        claim,
    })
}
