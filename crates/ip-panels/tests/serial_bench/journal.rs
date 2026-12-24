//! The fake port's records as the oracle writes them: writes in a row are one
//! line with their length and hash, reads in a row one letter.

use ip_transport::{FakeDevice, Operation, TransportKind};

/// FNV-1a, 64 bits, as in the oracle.
fn hash(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[derive(Default)]
struct Burst {
    timeout: u32,
    sizes: Vec<usize>,
    data: Vec<u8>,
}

impl Burst {
    fn line(&self) -> String {
        let head: String = self
            .data
            .iter()
            .take(16)
            .map(|b| format!("{b:02x}"))
            .collect();
        let min = self.sizes.iter().min().unwrap_or(&0);
        let max = self.sizes.iter().max().unwrap_or(&0);
        let (timeout, writes, length) = (self.timeout, self.sizes.len(), self.data.len());
        format!(
            "W {timeout} {writes} {length} {min} {max} {:016x} {head}",
            hash(&self.data)
        )
    }
}

fn flush(lines: &mut Vec<String>, burst: &mut Burst) {
    if !burst.sizes.is_empty() {
        lines.push(std::mem::take(burst).line());
    }
}

/// The journal of a port, with a `T` line before the record of each mark.
pub fn journal(port: &FakeDevice, marks: &[(usize, String)]) -> Vec<String> {
    let records = port.records();
    let (mut lines, mut burst) = (Vec::new(), Burst::default());
    let mut marks = marks.iter().peekable();
    for (at, record) in records.iter().enumerate() {
        while let Some((_, text)) = marks.next_if(|(mark, _)| *mark <= at) {
            flush(&mut lines, &mut burst);
            lines.push(format!("T {text}"));
        }
        let timeout = record.timeout.map_or(0, |t| t.as_millis());
        if let Operation::SerialWrite(data) = &record.operation {
            burst.timeout = timeout;
            burst.sizes.push(data.len());
            burst.data.extend_from_slice(data);
            continue;
        }
        let line = match &record.operation {
            Operation::SerialRead { .. } => format!("R {timeout}"),
            Operation::DiscardInput => "C discard-in".to_owned(),
            Operation::DiscardOutput => "C discard-out".to_owned(),
            Operation::Closed(TransportKind::Serial) => "C close".to_owned(),
            _ => continue,
        };
        flush(&mut lines, &mut burst);
        if !(line.starts_with('R') && lines.last() == Some(&line)) {
            lines.push(line);
        }
    }
    flush(&mut lines, &mut burst);
    lines.extend(marks.map(|(_, text)| format!("T {text}")));
    lines
}

/// Every write, in order.
pub fn writes(port: &FakeDevice) -> Vec<Vec<u8>> {
    let records = port.records().into_iter();
    records
        .filter_map(|record| match record.operation {
            Operation::SerialWrite(data) => Some(data),
            _ => None,
        })
        .collect()
}
