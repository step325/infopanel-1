//! Hand-made HWiNFO blocks and oracle files shared by the integration tests.
// Each test binary uses only part of this module.
#![allow(dead_code)]

pub mod monitor;
pub mod sample;

pub const LIVE: u32 = 0x5369_5748;
pub const DEAD: u32 = 0x4445_4144;
pub const HEADER: usize = 44;
pub const GROUP: usize = 264;
pub const READING: usize = 316;

/// Block written by `tools/oracle/hwinfo` with the original C# structures.
pub const SAMPLE: &[u8] = include_bytes!("../data/hwinfo_sample.bin");
/// What the C# reader stored from that block.
pub const SAMPLE_TSV: &str = include_str!("../data/hwinfo_sample.tsv");

/// Tab separated rows of the oracle output that start with `tag`.
pub fn rows<'a>(tsv: &'a str, tag: &str) -> Vec<Vec<&'a str>> {
    tsv.lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|fields| fields[0] == tag)
        .collect()
}

#[derive(Clone, Copy)]
pub struct Group {
    pub id: u32,
    pub instance: u32,
}

#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub group: u32,
    pub id: u32,
    pub name: &'a [u8],
    pub unit: &'a [u8],
    pub value: f64,
}

pub fn row(group: u32, id: u32, name: &str, value: f64) -> Row<'_> {
    Row {
        group,
        id,
        name: name.as_bytes(),
        unit: b"x",
        value,
    }
}

pub fn put_u32(block: &mut [u8], at: usize, value: u32) {
    block[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_bytes(block: &mut [u8], at: usize, bytes: &[u8]) {
    block[at..at + bytes.len()].copy_from_slice(bytes);
}

/// A block with the documented offsets (analysis 04, section 3.2) and no padding.
pub fn block(groups: &[Group], rows: &[Row<'_>]) -> Vec<u8> {
    let rows_at = HEADER + groups.len() * GROUP;
    let mut block = vec![0; rows_at + rows.len() * READING];
    let header = [
        (0, LIVE),
        (20, HEADER as u32),
        (24, GROUP as u32),
        (28, groups.len() as u32),
        (32, rows_at as u32),
        (36, READING as u32),
        (40, rows.len() as u32),
    ];
    for (at, value) in header {
        put_u32(&mut block, at, value);
    }
    for (i, group) in groups.iter().enumerate() {
        let at = HEADER + i * GROUP;
        put_u32(&mut block, at, group.id);
        put_u32(&mut block, at + 4, group.instance);
    }
    for (i, row) in rows.iter().enumerate() {
        let at = rows_at + i * READING;
        put_u32(&mut block, at, 1);
        put_u32(&mut block, at + 4, row.group);
        put_u32(&mut block, at + 8, row.id);
        put_bytes(&mut block, at + 12, row.name);
        put_bytes(&mut block, at + 268, row.unit);
        put_bytes(&mut block, at + 284, &row.value.to_le_bytes());
    }
    block
}

/// Writes the original name of group `group` into a block made by [`block`].
pub fn name_group(block: &mut [u8], group: usize, name: &[u8]) {
    put_bytes(block, HEADER + group * GROUP + 8, name);
}

/// A live memory with one group called `group` and one reading (group 7, entry 1).
pub fn pc(group: &str, value: f64) -> Vec<u8> {
    let groups = [Group { id: 7, instance: 0 }];
    let mut bytes = block(&groups, &[row(0, 1, "CPU", value)]);
    name_group(&mut bytes, 0, group.as_bytes());
    bytes
}
