//! The journal of the fake port in the form of `tools/oracle/jonsbo`.

use ip_transport::{FakeDevice, Operation, TransportKind};

fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Deadline, length, FNV-1a hash and first 32 bytes.
pub fn write_line(millis: u32, data: &[u8]) -> String {
    let hash = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let head = hex(&data[..data.len().min(32)]);
    format!("W {millis} {} {hash:016x} {head}", data.len())
}

/// Every transfer; reads in a row are one line.
pub fn journal(port: &FakeDevice) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for record in port.records() {
        let millis = record.timeout.map_or(0, |timeout| timeout.as_millis());
        let line = match &record.operation {
            Operation::SerialWrite(data) => write_line(millis, data),
            Operation::SerialRead { .. } => "R".to_owned(),
            Operation::DiscardInput => "discard-in".to_owned(),
            Operation::Closed(TransportKind::Serial) => "close".to_owned(),
            _ => continue,
        };
        if !(line == "R" && lines.last() == Some(&line)) {
            lines.push(line);
        }
    }
    lines
}

/// The transfers of one case of `data/jpeg_serial/sessions.txt`; the opening of
/// the port and what the C# shows are left to the tests that ask for them.
pub fn case(wanted: &str) -> Vec<String> {
    let start = format!("case {wanted}");
    let lines = include_str!("../data/jpeg_serial/sessions.txt").lines();
    let lines = lines.skip_while(|line| *line != start).skip(1);
    let lines = lines.take_while(|line| !line.starts_with("case "));
    let other = ["open ", "name ", "error "];
    let kept = lines.filter(|line| !other.iter().any(|word| line.starts_with(word)));
    let kept: Vec<String> = kept.map(str::to_owned).collect();
    assert!(!kept.is_empty(), "no case {wanted}");
    kept
}

/// The bytes of every write, in order.
pub fn writes(port: &FakeDevice) -> Vec<Vec<u8>> {
    let records = port.records().into_iter();
    records
        .filter_map(|record| match record.operation {
            Operation::SerialWrite(data) => Some(data),
            _ => None,
        })
        .collect()
}
