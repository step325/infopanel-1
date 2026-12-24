//! The journal of a fake device in the form of `tools/oracle/thermalright`.

use ip_transport::{FakeDevice, Operation};

/// Length, FNV-1a hash and first 64 bytes.
pub fn line(data: &[u8]) -> String {
    let hash = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let head: String = data.iter().take(64).map(|b| format!("{b:02x}")).collect();
    let head = if head.is_empty() { "-" } else { &head };
    format!("{} {hash:016x} {head}", data.len())
}

/// Every transfer. HidSharp counts the report number, so it is put back.
pub fn journal(panel: &FakeDevice) -> Vec<String> {
    let records = panel.records().into_iter();
    records
        .filter_map(|record| {
            let millis = record.timeout?.as_millis();
            Some(match record.operation {
                Operation::BulkWrite { endpoint, data } => {
                    format!("W {:02x} {millis} {}", endpoint.address(), line(&data))
                }
                Operation::ZeroLengthPacket { endpoint } => {
                    format!("W {:02x} {millis} {}", endpoint.address(), line(&[]))
                }
                Operation::BulkRead { endpoint, capacity } => {
                    format!("R {:02x} {millis} {capacity}", endpoint.address())
                }
                Operation::HidWrite { id, data } => {
                    let report = [&[id.number_byte()][..], &data].concat();
                    format!("H {millis} {}", line(&report))
                }
                Operation::HidRead { capacity } => format!("h {millis} {}", capacity + 1),
                _ => return None,
            })
        })
        .collect()
}
