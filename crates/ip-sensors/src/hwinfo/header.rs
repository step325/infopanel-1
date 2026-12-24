//! The 44 byte header, checked before anything it says is believed.

use super::{LayoutError, Region};

const DEAD: u32 = 0x4445_4144;
const MIN_SENSOR_STRIDE: u32 = 264;
const MIN_READING_STRIDE: u32 = 316;
/// Limits far above real machines, which have hundreds or a few thousand readings.
const MAX_ELEMENTS: u32 = 65_536;
const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// A validated array: `count` elements, `stride` bytes apart, ending at `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) offset: usize,
    pub(crate) stride: usize,
    pub(crate) count: usize,
    pub(crate) end: usize,
}

impl Span {
    fn check(region: Region, offset: u32, stride: u32, count: u32) -> Result<Self, LayoutError> {
        if count == 0 {
            let (offset, stride, count, end) = (0, 0, 0, Header::SIZE);
            return Ok(Self {
                offset,
                stride,
                count,
                end,
            });
        }
        if count > MAX_ELEMENTS {
            return Err(LayoutError::TooMany { region, count });
        }
        let min_stride = match region {
            Region::Sensors => MIN_SENSOR_STRIDE,
            Region::Readings => MIN_READING_STRIDE,
        };
        if stride < min_stride {
            return Err(LayoutError::StrideTooSmall { region, stride });
        }
        if (offset as usize) < Header::SIZE {
            return Err(LayoutError::InsideHeader { region, offset });
        }
        let end = u64::from(offset) + u64::from(stride) * u64::from(count);
        if end > MAX_BYTES {
            return Err(LayoutError::TooLarge { region, end });
        }
        let (offset, stride) = (offset as usize, stride as usize);
        let (count, end) = (count as usize, end as usize);
        Ok(Self {
            offset,
            stride,
            count,
            end,
        })
    }
}

/// The validated header of the shared memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Time of the last update by HWiNFO; useful only to notice a change.
    pub poll_time: i64,
    pub(crate) sensors: Span,
    pub(crate) readings: Span,
}

impl Header {
    /// Bytes of the header.
    pub const SIZE: usize = 44;

    /// Reads and validates the header at the start of `bytes`.
    pub fn parse(bytes: &[u8]) -> Result<Self, LayoutError> {
        let short = LayoutError::TooShort { len: bytes.len() };
        let Some(raw) = bytes.first_chunk::<{ Self::SIZE }>() else {
            return Err(short);
        };
        let word = |at: usize| u32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]]);
        if word(0) == DEAD {
            return Err(LayoutError::Dead);
        }
        let poll_time = u64::from(word(12)) | (u64::from(word(16)) << 32);
        Ok(Self {
            poll_time: poll_time.cast_signed(),
            sensors: Span::check(Region::Sensors, word(20), word(24), word(28))?,
            readings: Span::check(Region::Readings, word(32), word(36), word(40))?,
        })
    }

    /// Bytes to copy from the memory to hold everything the header describes.
    pub fn required_len(&self) -> usize {
        self.sensors.end.max(self.readings.end)
    }
}
