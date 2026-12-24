//! `SG_IO` on a `/dev/sgN`.
#![allow(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;

use crate::wire::{Direction, SgPointers, inquiry, parse_inquiry, sg_header, sg_outcome};
use crate::{DeviceInfo, ScsiData, ScsiDescriptor, ScsiTransport, Timeout, TransportError};

const SG_IO: libc::Ioctl = 0x2285;
const SENSE: usize = 32;

struct SgDisk {
    file: File,
}

pub(crate) fn open(info: &DeviceInfo) -> Result<Box<dyn ScsiTransport>, TransportError> {
    let file = OpenOptions::new().read(true).write(true).open(&info.path);
    let file = file.map_err(|error| TransportError::from_io(&error))?;
    Ok(Box::new(SgDisk { file }))
}

/// Address, length and direction of the data of a command.
fn data_of(data: ScsiData<'_>) -> (u64, usize, Direction) {
    match data {
        ScsiData::None => (0, 0, Direction::None),
        ScsiData::In(buffer) => (buffer.as_mut_ptr() as u64, buffer.len(), Direction::In),
        ScsiData::Out(bytes) => (bytes.as_ptr() as u64, bytes.len(), Direction::Out),
    }
}

impl ScsiTransport for SgDisk {
    /// The answer of the open disk itself to `INQUIRY`.
    fn describe(&mut self, timeout: Timeout) -> Result<ScsiDescriptor, TransportError> {
        let mut reply = [0; 36];
        self.execute(&inquiry(), ScsiData::In(&mut reply), timeout)?;
        Ok(parse_inquiry(&reply))
    }

    fn execute(
        &mut self,
        cdb: &[u8],
        data: ScsiData<'_>,
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let command = u8::try_from(cdb.len()).ok().filter(|&n| n > 0);
        let command = command.ok_or(TransportError::InvalidRequest("command block length"))?;
        let (address, length, direction) = data_of(data);
        let too_long = TransportError::InvalidRequest("data too long");
        let stated = u32::try_from(length).map_err(|_| too_long)?;
        let mut sense = [0; SENSE];
        let pointers = SgPointers {
            data: address,
            command: cdb.as_ptr() as u64,
            sense: sense.as_mut_ptr() as u64,
        };
        let mut header = sg_header(command, stated, direction, pointers, timeout);
        // SAFETY: `header` has the 88 bytes of `sg_io_hdr_t`, which the kernel
        // copies. Its three pointers are to `cdb`, `sense` and the buffer of
        // `data`, all alive until the call returns and as long as the header
        // says (`command`, 32 and `stated`). The kernel writes only to the
        // header, to `sense` and, for `Direction::In`, to the `&mut` buffer.
        let code = unsafe { libc::ioctl(self.file.as_raw_fd(), SG_IO, header.as_mut_ptr()) };
        if code < 0 {
            return Err(TransportError::from_io(&std::io::Error::last_os_error()));
        }
        sg_outcome(&header, &sense, length)
    }
}
