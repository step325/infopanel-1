//! The reports in the form of `tools/oracle/thermaltake`.

use ip_transport::Operation;

use super::Bench;

pub fn bytes(hex: &str) -> Vec<u8> {
    let pairs = (0..hex.len() / 2).map(|at| &hex[at * 2..at * 2 + 2]);
    pairs.map(|p| u8::from_str_radix(p, 16).unwrap()).collect()
}

pub fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// A command report without its last zeros, as the oracle writes it.
pub fn trimmed(packet: &[u8]) -> Vec<u8> {
    let used = packet.iter().rposition(|&b| b != 0).map_or(0, |at| at + 1);
    [&[0][..], &packet[..used]].concat()
}

/// Command, number, date and body of an observed command report.
pub fn parts(report: &[u8]) -> (String, u32, u64, Option<String>) {
    let length = usize::from(report[3]);
    // `len` counts the five bytes of the frame.
    let text = String::from_utf8(report[4..4 + length - 5].to_vec()).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    let mut lines = head.split("\r\n");
    let command = lines.next().unwrap().to_owned();
    let number = lines.next().unwrap().strip_prefix("SeqNumber=").unwrap();
    let date = lines.next().unwrap().strip_prefix("Date=").unwrap();
    let body = head.contains("ContentType=json").then(|| body.to_owned());
    (
        command,
        number.parse().unwrap(),
        date.parse().unwrap(),
        body,
    )
}

/// Date and checksum put to zero: each run of the original has its own.
pub fn undated(line: &str) -> String {
    let Some(rest) = line.strip_prefix("C ") else {
        return line.to_owned();
    };
    let (head, report) = rest.rsplit_once(' ').unwrap();
    let mut report = bytes(report);
    let at = report.windows(5).position(|w| w == b"Date=").unwrap() + 5;
    report[at..at + 13].fill(b'0');
    let end = report.len() - 2;
    report[end] = 0;
    format!("C {head} {}", hex(&report))
}

pub fn journal(bench: &Bench) -> Vec<String> {
    let records = bench.panel.records().into_iter();
    records
        .filter_map(|record| {
            let millis = record.timeout?.as_millis();
            Some(match record.operation {
                Operation::HidWrite { id, data } if data[0] == 0x5a => {
                    let report = trimmed(&data);
                    assert_eq!(id.number_byte(), 0);
                    format!("C {millis} {} {}", data.len() + 1, hex(&report))
                }
                Operation::HidWrite { id, data } => {
                    let report = [&[id.number_byte()][..], &data].concat();
                    let hash = report.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
                        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
                    });
                    let head = hex(&report[..64]);
                    format!("H {millis} {} {hash:016x} {head}", report.len())
                }
                Operation::HidRead { capacity } => format!("h {millis} {}", capacity + 1),
                _ => return None,
            })
        })
        .collect()
}
