//! Pure parser of the HWiNFO shared memory (`Global\HWiNFO_SENS_SM2`).
//!
//! The reader opens the memory, takes [`Header::SIZE`] bytes, asks
//! [`Header::required_len`] how much to copy, and parses the copy. Comparing the header
//! before and after the copy detects a write in progress.
//!
//! Nothing is remembered between calls: groups are read every time, so memory that was
//! still empty, or a group added later, is seen at the next parse.

mod codepage;
mod entries;
mod error;
mod header;
mod kind;
mod layout;

pub use codepage::CodePage;
pub use error::{LayoutError, Region};
pub use header::Header;
pub use kind::HwInfoKind;
pub use layout::{Layout, ReadingBlock, SensorBlock, parse};
