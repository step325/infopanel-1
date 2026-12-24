//! The sensor groups and the readings, field by field.

use std::sync::Arc;

use super::header::Span;
use super::{CodePage, Header, HwInfoKind, LayoutError, Region};

const NAME: usize = 128;
const UNIT: usize = 16;

/// A sensor group (`HWHASH_HEADER`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorBlock {
    /// Identifier of the group.
    pub id: u32,
    /// Instance of the group.
    pub instance: u32,
    /// Original name.
    pub name_default: Arc<str>,
    /// Name chosen by the user in HWiNFO.
    pub name_custom: Arc<str>,
}

/// A reading (`HWHASH_ELEMENT`).
#[derive(Debug, Clone, PartialEq)]
pub struct ReadingBlock {
    /// Quantity measured.
    pub kind: HwInfoKind,
    /// Position of its group among the groups.
    pub sensor_index: u32,
    /// Identifier of the reading inside the group.
    pub id: u32,
    /// Original name.
    pub name_default: Arc<str>,
    /// Name chosen by the user in HWiNFO.
    pub name_custom: Arc<str>,
    /// Unit.
    pub unit: Arc<str>,
    /// Current value.
    pub value: f64,
    /// Lowest value.
    pub min: f64,
    /// Highest value.
    pub max: f64,
    /// Average value.
    pub average: f64,
}

/// Everything one copy of the memory holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// The header.
    pub header: Header,
    /// The sensor groups, in order.
    pub sensors: Vec<SensorBlock>,
    /// The readings, in HWiNFO order.
    pub readings: Vec<ReadingBlock>,
}

/// Parses a copy of the shared memory, taking strings from `code_page`.
pub fn parse(bytes: &[u8], code_page: CodePage) -> Result<Layout, LayoutError> {
    let header = Header::parse(bytes)?;
    let sensors = elements(bytes, header.sensors, Region::Sensors)?;
    let readings = elements(bytes, header.readings, Region::Readings)?;
    Ok(Layout {
        header,
        sensors: sensors.map(|b| sensor(b, code_page)).collect(),
        readings: readings.map(|b| reading(b, code_page)).collect(),
    })
}

/// The elements of an array, each `stride` bytes long (never shorter than its fields).
fn elements(
    bytes: &[u8],
    span: Span,
    region: Region,
) -> Result<impl Iterator<Item = &[u8]>, LayoutError> {
    let (end, len) = (span.end, bytes.len());
    let out_of_bounds = LayoutError::OutOfBounds { region, end, len };
    let array = if span.count == 0 {
        &[]
    } else {
        bytes.get(span.offset..end).ok_or(out_of_bounds)?
    };
    Ok(array.chunks_exact(span.stride.max(1)))
}

fn sensor(block: &[u8], code_page: CodePage) -> SensorBlock {
    SensorBlock {
        id: u32::from_le_bytes(field(block, 0)),
        instance: u32::from_le_bytes(field(block, 4)),
        name_default: code_page.decode(&block[8..8 + NAME]),
        name_custom: code_page.decode(&block[136..136 + NAME]),
    }
}

fn reading(block: &[u8], code_page: CodePage) -> ReadingBlock {
    let number = |at| f64::from_le_bytes(field(block, at));
    ReadingBlock {
        kind: HwInfoKind::from_raw(u32::from_le_bytes(field(block, 0))),
        sensor_index: u32::from_le_bytes(field(block, 4)),
        id: u32::from_le_bytes(field(block, 8)),
        name_default: code_page.decode(&block[12..12 + NAME]),
        name_custom: code_page.decode(&block[140..140 + NAME]),
        unit: code_page.decode(&block[268..268 + UNIT]),
        value: number(284),
        min: number(292),
        max: number(300),
        average: number(308),
    }
}

/// `N` bytes at `at`. The caller's block is at least as long as the documented fields.
fn field<const N: usize>(block: &[u8], at: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&block[at..at + N]);
    out
}
