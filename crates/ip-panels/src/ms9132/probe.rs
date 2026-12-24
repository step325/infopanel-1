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

/// The native size the EDID says; none if the block is not one.
pub(super) fn size(
    control: &mut Control,
    clock: &dyn Clock,
) -> Result<Option<(u32, u32)>, TransportError> {
    let mut block = [0; BLOCK];
    for offset in OFFSETS {
        let data = control.exchange(&edid_read(offset), HID_TIMEOUT)?;
        clock.sleep(WAIT);
        let at = usize::from(offset);
        block[at..at + 4].copy_from_slice(&data[..4]);
    }
    Ok(parse_edid(&block).and_then(|edid| edid.size))
}
