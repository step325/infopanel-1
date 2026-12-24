//! Why a copy of the memory cannot be used.

use thiserror::Error;

use super::OpenError;

/// Why the memory of a connection could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReadError {
    /// It could not be opened.
    #[error(transparent)]
    Open(#[from] OpenError),
    /// It is dead, or not laid out as expected.
    #[error(transparent)]
    Layout(#[from] LayoutError),
    /// HWiNFO kept writing while it was being copied.
    #[error("the shared memory changed during every copy")]
    Busy,
}

/// One of the two arrays described by the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    /// The sensor groups.
    Sensors,
    /// The readings.
    Readings,
}

/// The bytes are not a live, well formed HWiNFO memory.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LayoutError {
    /// Fewer bytes than the header.
    #[error("{len} bytes are shorter than the header")]
    TooShort {
        /// Bytes available.
        len: usize,
    },
    /// HWiNFO marked the memory as `DEAD`: close it and open it again later.
    #[error("the shared memory is marked dead")]
    Dead,
    /// Elements closer to each other than the fields they must hold.
    #[error("{region:?}: stride {stride} is too small")]
    StrideTooSmall {
        /// Array concerned.
        region: Region,
        /// Stride declared by the header.
        stride: u32,
    },
    /// More elements than any real machine has.
    #[error("{region:?}: {count} elements are too many")]
    TooMany {
        /// Array concerned.
        region: Region,
        /// Count declared by the header.
        count: u32,
    },
    /// An array that starts before the end of the header.
    #[error("{region:?}: offset {offset} is inside the header")]
    InsideHeader {
        /// Array concerned.
        region: Region,
        /// Offset declared by the header.
        offset: u32,
    },
    /// An array that ends beyond any plausible size of the memory.
    #[error("{region:?}: the end at byte {end} is implausibly far")]
    TooLarge {
        /// Array concerned.
        region: Region,
        /// End declared by the header.
        end: u64,
    },
    /// An array that ends beyond the bytes available.
    #[error("{region:?}: {end} bytes needed, {len} available")]
    OutOfBounds {
        /// Array concerned.
        region: Region,
        /// End declared by the header.
        end: usize,
        /// Bytes available.
        len: usize,
    },
}
