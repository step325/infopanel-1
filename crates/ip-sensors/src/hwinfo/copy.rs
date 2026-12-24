//! A copy of the memory that HWiNFO did not change while it was being made.

use super::{Header, LayoutError, Memory, ReadError};

impl From<CopyError> for ReadError {
    fn from(error: CopyError) -> Self {
        match error {
            CopyError::Layout(error) => Self::Layout(error),
            CopyError::Torn => Self::Busy,
        }
    }
}

const ATTEMPTS: usize = 3;

/// Why no usable copy was obtained.
#[derive(Debug)]
pub(crate) enum CopyError {
    /// The header is not one of a live, well formed memory.
    Layout(LayoutError),
    /// The header changed during every attempt.
    Torn,
}

/// Copies what the header describes, and keeps the copy only if the header (which holds
/// the time of the last update) is the same before, inside and after it.
pub(crate) fn stable_copy(memory: &impl Memory) -> Result<Vec<u8>, CopyError> {
    for _ in 0..ATTEMPTS {
        let before = memory.copy(Header::SIZE);
        let header = Header::parse(&before).map_err(CopyError::Layout)?;
        let bytes = memory.copy(header.required_len());
        let after = memory.copy(Header::SIZE);
        if bytes.starts_with(&before) && before == after {
            return Ok(bytes);
        }
    }
    Err(CopyError::Torn)
}
