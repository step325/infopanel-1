//! The end of a long file of the data folder, as the Logs page shows it.

use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

use crate::error::io_error;
use crate::{DataDir, StoreError};

/// The last bytes of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tail {
    /// What was read, from the start of a line.
    pub bytes: Vec<u8>,
    /// The file holds more than was asked for: its beginning is not here.
    pub cut: bool,
}

/// The file is measured on what was opened, not asked again by its name.
fn end_of(mut file: File, limit: u64) -> io::Result<Tail> {
    let length = file.metadata()?.len();
    let cut = length > limit;
    // One byte more, to know whether the cut is between two lines.
    let room = limit.saturating_add(1);
    file.seek(SeekFrom::Start(length.saturating_sub(room)))?;
    let mut bytes = Vec::new();
    file.take(room).read_to_end(&mut bytes)?;
    if cut && let Some(end) = bytes.iter().position(|&byte| byte == b'\n') {
        bytes.drain(..=end);
    }
    Ok(Tail { bytes, cut })
}

impl DataDir {
    /// The last `limit` bytes at most of a file of the data folder, `None` when there is
    /// none. Read as [`DataDir::read`] does: in the strict mode not through a link.
    pub fn read_tail(&self, path: &Path, limit: u64) -> Result<Option<Tail>, StoreError> {
        self.check_no_link(path)?;
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error("read", path)(error)),
        };
        end_of(file, limit)
            .map(Some)
            .map_err(io_error("read", path))
    }
}
