//! An open SCSI panel: check of the disk, poll, init and pictures
//! (`TDT:448-556`).

use std::time::Duration;

use ip_transport::{ScsiData, ScsiTransport, Timeout, TransportError};

use super::channel::Channel;
use super::chizhu_link::OPEN_TIMEOUT;
use super::discovery::is_usblcd_vendor;
use super::opened::{Opened, Shape, pause};
use super::scsi::{INIT, POLL, SMALL_BLOCK, block_size, picture_command, resolution};
use super::{Identity, ThermalrightConfig, ThermalrightLinks, ThermalrightModel, scsi_cdb};
use crate::message::send_message;
use crate::{PanelError, RunContext};

/// `TimeOutValue` of the C#.
const TIMEOUT: Timeout = Timeout::from_millis(10_000);
const ATTEMPTS: u32 = 5;
const AFTER_FAILURE: Duration = Duration::from_millis(1000);
const BOOT_WAIT: Duration = Duration::from_millis(3000);
const BOOTING: [u8; 4] = [0xa1, 0xa2, 0xa3, 0xa4];

pub(super) struct ScsiLink {
    disk: Box<dyn ScsiTransport>,
    /// Bytes of each block.
    block: usize,
}

/// One command that writes `data` whole.
fn command(
    disk: &mut dyn ScsiTransport,
    command: u32,
    data: &[u8],
    timeout: Timeout,
) -> Result<(), TransportError> {
    // A block of 65,536 bytes at most.
    let block = scsi_cdb(command, data.len() as u32);
    let written = disk.execute(&block, ScsiData::Out(data), timeout)?;
    let expected = data.len();
    match written < expected {
        true => Err(TransportError::ShortWrite { expected, written }),
        false => Ok(()),
    }
}

impl ScsiLink {
    /// The blocks of a picture are one message.
    pub(super) fn send(&mut self, data: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        let blocks: Vec<&[u8]> = data.chunks(self.block).collect();
        let mut index = 0;
        send_message(&blocks, TIMEOUT, context, |data, timeout| {
            let number = picture_command(index);
            index += 1;
            command(self.disk.as_mut(), number, data, timeout)
        })
    }
}

/// The size the panel answers; none if it answers no poll or an unknown byte,
/// where the C# goes on with the size of the saved model. A panel still booting
/// after five polls is left for the next opening; the C# sends it the pictures.
fn poll(
    disk: &mut dyn ScsiTransport,
    context: RunContext<'_>,
) -> Result<Option<(u32, u32)>, PanelError> {
    let block = scsi_cdb(POLL, SMALL_BLOCK as u32);
    let mut reply = vec![0; SMALL_BLOCK];
    let mut booting = false;
    for _ in 0..ATTEMPTS {
        reply.fill(0);
        let outcome = disk.execute(&block, ScsiData::In(&mut reply), TIMEOUT);
        booting = outcome.is_ok() && reply[4..8] == BOOTING;
        let wait = match outcome {
            Ok(_) if booting => BOOT_WAIT,
            Ok(_) => return Ok(resolution(reply[0])),
            Err(TransportError::Disconnected) => {
                return Err(TransportError::Disconnected.into());
            }
            Err(_) => AFTER_FAILURE,
        };
        pause(wait, context)?;
    }
    match booting {
        true => Err(PanelError::Handshake("the panel is still booting")),
        false => Ok(None),
    }
}

/// Opens the disk and, before any command, checks that it is still the panel: a
/// disk number passes to another disk.
pub(super) fn open(
    links: &mut ThermalrightLinks,
    config: &ThermalrightConfig,
    saved: &'static ThermalrightModel,
    reached: &mut bool,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let (device, claim) = links.disk(&config.device_id, &config.location)?;
    let mut disk = links.opener.open_scsi(&device, OPEN_TIMEOUT)?;
    if !is_usblcd_vendor(&disk.describe(OPEN_TIMEOUT)?.vendor) {
        return Err(PanelError::NotFound);
    }
    let polled = poll(disk.as_mut(), context).inspect_err(|error| {
        // A panel still booting answered: it was reached.
        *reached = matches!(error, PanelError::Handshake(_));
    });
    let (width, height) = polled?.unwrap_or((saved.width, saved.height));
    let zeros = vec![0; SMALL_BLOCK];
    send_message(&[&zeros], TIMEOUT, context, |data, timeout| {
        command(disk.as_mut(), INIT, data, timeout)
    })?;
    *reached = true;
    let shape = Shape {
        width,
        height,
        ..Shape::of(saved)
    };
    let link = ScsiLink {
        disk,
        block: block_size(width * height),
    };
    let identity = Identity {
        model: saved,
        serial_number: None,
        details: None,
    };
    Ok(Opened {
        channel: Channel::Scsi(link),
        identity,
        shape,
        claim,
    })
}
