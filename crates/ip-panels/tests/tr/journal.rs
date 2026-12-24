//! The journal of a fake device in the form of `tools/oracle/thermalright`.

use ip_transport::{Endpoint, FakeDevice, Operation};

/// Length, FNV-1a hash and first 64 bytes.
pub fn line(data: &[u8]) -> String {
    let hash = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let head = hex(&data[..data.len().min(64)]);
    let head = if head.is_empty() { "-" } else { &head };
    format!("{} {hash:016x} {head}", data.len())
}

pub fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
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
                Operation::PendingRead { endpoint, capacity } => {
                    format!("R {:02x} {millis} {capacity}", endpoint.address())
                }
                Operation::ClearHalt { endpoint } => {
                    let address = match endpoint {
                        Endpoint::Out(out) => out.address(),
                        Endpoint::In(into) => into.address(),
                    };
                    format!("reset {address:02x}")
                }
                // 92: the structure of the C#, which the transport builds.
                Operation::ScsiIn { cdb, capacity } => {
                    format!("S in {} 92 {} {capacity}", millis / 1000, hex(&cdb))
                }
                Operation::ScsiOut { cdb, data } => {
                    let (secs, cdb) = (millis / 1000, hex(&cdb));
                    format!("S out {secs} 92 {cdb} {}", line(&data))
                }
                _ => return None,
            })
        })
        .collect()
}
