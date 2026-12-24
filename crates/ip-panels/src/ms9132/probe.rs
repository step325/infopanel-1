//! Reading the size of a panel without programming the bridge
//! (`Ms9132PanelProbe.cs` of the Linux port), four bytes a request as the
//! Windows capture does.

use std::time::Duration;

use ip_transport::{Clock, TransportError};

use super::control::{Control, HID_TIMEOUT};
use super::edid::{BLOCK, parse_edid};
use super::tables::edid_read;

/// The header and the preferred timing.
const OFFSETS: [u8; 5] = [0x00, 0x04, 0x34, 0x38, 0x3c];
const WAIT: Duration = Duration::from_millis(3);

/// What the probe got of a HID interface that takes its reports.
pub(super) enum Probe {
    /// The native size the EDID says; none if the block is not one.
    Read(Option<(u32, u32)>),
    /// A reply did not come.
    Silent,
}

/// Asks for the size. An error is an interface that does not take the reports.
pub(super) fn size(control: &mut Control, clock: &dyn Clock) -> Result<Probe, TransportError> {
    let mut block = [0; BLOCK];
    for offset in OFFSETS {
        control.set(&edid_read(offset), HID_TIMEOUT)?;
        let Ok(data) = control.reply(HID_TIMEOUT) else {
            return Ok(Probe::Silent);
        };
        clock.sleep(WAIT);
        let at = usize::from(offset);
        block[at..at + 4].copy_from_slice(&data[..4]);
    }
    let size = parse_edid(&block).and_then(|edid| edid.size);
    Ok(Probe::Read(size))
}
