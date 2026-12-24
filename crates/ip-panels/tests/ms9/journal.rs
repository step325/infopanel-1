//! The journal of the fake bridge in the form of `tools/oracle/jonsbo`.

use std::time::Duration;

use ip_transport::{FakeClock, FakeDevice, Operation, Record};

fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Length, FNV-1a hash and first 32 bytes.
fn describe(data: &[u8]) -> String {
    let hash = data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let head = hex(&data[..data.len().min(32)]);
    format!("{} {hash:016x} {head}", data.len())
}

fn line(record: &Record) -> Option<String> {
    Some(match &record.operation {
        Operation::SetFeature { id, data } => {
            format!("set {:02x}{}", id.number_byte(), hex(data))
        }
        Operation::GetFeature { .. } => "get".to_owned(),
        Operation::BulkWrite { endpoint, data } => {
            let millis = record.timeout.map_or(0, |timeout| timeout.as_millis());
            format!("W {} {millis} {}", endpoint.address(), describe(data))
        }
        Operation::ClearHalt { .. } => "reset".to_owned(),
        _ => return None,
    })
}

/// Every transfer, the waits between them read off the clock.
pub fn journal(panel: &FakeDevice, clock: &FakeClock) -> Vec<String> {
    let records = panel.records();
    let now = ip_transport::Clock::now(clock);
    let mut lines = Vec::new();
    for (at, record) in records.iter().enumerate() {
        lines.extend(line(record));
        let next = records.get(at + 1).map_or(now, |next| next.at);
        let waited = next.saturating_sub(record.at);
        if waited > Duration::ZERO {
            lines.push(format!("sleep {}", waited.as_millis()));
        }
    }
    lines
}
