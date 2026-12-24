//! The bytes of an invented PC, so that there is something to see without HWiNFO.

use super::Header;

const LIVE: u32 = 0x5369_5748;
const GROUP: usize = 264;
const READING: usize = 316;

/// Name of each group; its id is 7 for the first, then 8.
const GROUPS: [&[u8]; 2] = [b"CPU [#0]: Demo processor", b"GPU [#0]: Demo card"];

struct Demo {
    group: u32,
    id: u32,
    /// `SENSOR_READING_TYPE`.
    kind: u32,
    name: &'static [u8],
    /// In code page 1252.
    unit: &'static [u8],
    value: f64,
}

const fn demo(
    group: u32,
    id: u32,
    kind: u32,
    name: &'static [u8],
    unit: &'static [u8],
    value: f64,
) -> Demo {
    Demo {
        group,
        id,
        kind,
        name,
        unit,
        value,
    }
}

const READINGS: [Demo; 4] = [
    demo(0, 1, 1, b"CPU", b"\xb0C", 45.0),
    demo(0, 2, 7, b"Total CPU Usage", b"%", 12.5),
    demo(1, 1, 1, b"GPU Temperature", b"\xb0C", 38.0),
    demo(1, 2, 5, b"GPU Power", b"W", 27.4),
];

/// A live memory with the groups and readings above.
pub(crate) fn memory() -> Vec<u8> {
    let rows_at = Header::SIZE + GROUPS.len() * GROUP;
    let mut bytes = vec![0; rows_at + READINGS.len() * READING];
    let header = [
        (0, LIVE),
        (20, Header::SIZE as u32),
        (24, GROUP as u32),
        (28, GROUPS.len() as u32),
        (32, rows_at as u32),
        (36, READING as u32),
        (40, READINGS.len() as u32),
    ];
    for (at, value) in header {
        put(&mut bytes, at, &value.to_le_bytes());
    }
    for (i, name) in GROUPS.iter().enumerate() {
        let at = Header::SIZE + i * GROUP;
        put(&mut bytes, at, &(7 + i as u32).to_le_bytes());
        put(&mut bytes, at + 8, name);
    }
    for (i, reading) in READINGS.iter().enumerate() {
        put_reading(&mut bytes, rows_at + i * READING, reading);
    }
    bytes
}

fn put_reading(bytes: &mut [u8], at: usize, reading: &Demo) {
    put(bytes, at, &reading.kind.to_le_bytes());
    put(bytes, at + 4, &reading.group.to_le_bytes());
    put(bytes, at + 8, &reading.id.to_le_bytes());
    put(bytes, at + 12, reading.name);
    put(bytes, at + 268, reading.unit);
    // Value, minimum, maximum and average.
    for field in [284, 292, 300, 308] {
        put(bytes, at + field, &reading.value.to_le_bytes());
    }
}

fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
    bytes[at..at + value.len()].copy_from_slice(value);
}
