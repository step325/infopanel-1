//! `IOCTL_SCSI_PASS_THROUGH_DIRECT` on a `\\.\PhysicalDriveN`, which only an
//! administrator may open for writing.
#![allow(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;

use crate::deadline::within;
use crate::real::windows::{io_control, storage_descriptor};
use crate::wire::{Direction, sptd_buffer, sptd_outcome};
use crate::{DeviceInfo, ScsiData, ScsiDescriptor, ScsiTransport, Timeout, TransportError};

const PASS_THROUGH_DIRECT: u32 = 0x4_d014;
/// `FILE_SHARE_READ | FILE_SHARE_WRITE`, as the C# opens the disk.
const SHARE: u32 = 3;

struct Disk {
    file: File,
    /// A query past its deadline still holds the handle.
    lost: bool,
}

impl Disk {
    fn alive(&self) -> Result<(), TransportError> {
        match self.lost {
            true => Err(TransportError::Disconnected),
            false => Ok(()),
        }
    }
}

pub(crate) fn open(info: &DeviceInfo) -> Result<Box<dyn ScsiTransport>, TransportError> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).share_mode(SHARE);
    let file = options.open(&info.path);
    let file = file.map_err(|error| TransportError::from_io(&error))?;
    Ok(Box::new(Disk { file, lost: false }))
}

impl ScsiTransport for Disk {
    /// The query takes no deadline of its own: it runs on a thread.
    fn describe(&mut self, timeout: Timeout) -> Result<ScsiDescriptor, TransportError> {
        self.alive()?;
        let failed = |error: std::io::Error| TransportError::from_io(&error);
        let file = self.file.try_clone().map_err(failed)?;
        let answer = within(timeout, move || storage_descriptor(&file).map_err(failed));
        self.lost = matches!(answer, Err(TransportError::Timeout { .. }));
        answer
    }

    fn execute(
        &mut self,
        cdb: &[u8],
        data: ScsiData<'_>,
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        self.alive()?;
        let (address, length, direction) = match data {
            ScsiData::None => (0, 0, Direction::None),
            ScsiData::In(buffer) => (buffer.as_mut_ptr() as u64, buffer.len(), Direction::In),
            ScsiData::Out(bytes) => (bytes.as_ptr() as u64, bytes.len(), Direction::Out),
        };
        let request = sptd_buffer(cdb, length, direction, address, timeout)?;
        let mut reply = request;
        // SAFETY: the pointer in `request` is to the buffer of `data`, alive
        // until the call returns and `length` bytes long, as the request says;
        // the driver writes to it only for `Direction::In`, when it is a
        // `&mut`. The call is synchronous: the handle is not overlapped.
        let done = unsafe { io_control(&self.file, PASS_THROUGH_DIRECT, &request, &mut reply) };
        done.map_err(|error| TransportError::from_io(&error))?;
        sptd_outcome(&reply)
    }
}
