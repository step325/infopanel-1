//! The fake's records as the lines of `tools/oracle/turing`, the packets
//! decrypted and their time and date zeroed.

use cbc::cipher::{Array, BlockModeDecrypt, KeyIvInit};
use ip_transport::{FakeDevice, Operation, Record};

use crate::common::hex;

/// The 504 clear bytes of a packet; none for other data.
pub fn plain(data: &[u8]) -> Option<[u8; 504]> {
    if data.len() < 512 || data[504..512] != [0, 0, 0, 0, 0, 0, 0xa1, 0x1a] {
        return None;
    }
    let mut clear: [u8; 504] = data[..504].try_into().unwrap();
    let (blocks, _) = Array::slice_as_chunks_mut(&mut clear);
    let key = *b"slv3tuzx";
    cbc::Decryptor::<des::Des>::new(&key.into(), &key.into()).decrypt_blocks(blocks);
    Some(clear)
}

fn kind(data: &[u8]) -> &'static str {
    match data {
        [0x89, 0x50, 0x4e, 0x47, ..] => "png",
        [0xff, 0xd8, ..] => "jpeg",
        _ => "other",
    }
}

fn command(mut clear: [u8; 504]) -> String {
    clear[4..8].fill(0);
    if clear[0] == 51 {
        clear[8..15].fill(0);
    }
    let mut length = 500;
    while length > 8 && clear[length - 1] == 0 {
        length -= 1;
    }
    format!("cmd {} {}", hex(&clear[..length]), hex(&clear[500..]))
}

fn line(record: &Record) -> Option<String> {
    let millis = record.timeout.map_or(0, |timeout| timeout.as_millis());
    match &record.operation {
        Operation::BulkRead { endpoint, capacity } if *capacity == 64 => {
            Some(format!("F {:02x}", endpoint.address()))
        }
        Operation::BulkRead { endpoint, capacity } => {
            let endpoint = endpoint.address();
            Some(format!("R {endpoint:02x} {millis} {capacity}"))
        }
        Operation::BulkWrite { endpoint, data } => {
            let what = match plain(data) {
                Some(clear) if data.len() > 512 => {
                    let rest = &data[512..];
                    format!("{} +{} {}", command(clear), rest.len(), kind(rest))
                }
                Some(clear) => command(clear),
                None => format!("data {} {}", data.len(), kind(data)),
            };
            Some(format!("W {:02x} {millis} {what}", endpoint.address()))
        }
        _ => None,
    }
}

/// Everything read from and written to the screen.
pub fn journal(panel: &FakeDevice) -> Vec<String> {
    panel.records().iter().filter_map(line).collect()
}

/// The clear bytes of every command written, failed ones included.
pub fn commands(panel: &FakeDevice) -> Vec<[u8; 504]> {
    panel.sent().iter().filter_map(|data| plain(data)).collect()
}

/// The USB lines of one scenario of the oracle.
pub fn observed(lian_li: bool, scenario: &str) -> Vec<String> {
    let family = if lian_li { "lianli" } else { "turing" };
    let prefix = format!("{family} {scenario} ");
    let lines = include_str!("../data/cipher/sessions.txt").lines();
    lines
        .filter_map(|line| line.strip_prefix(&prefix))
        .filter(|line| !line.starts_with('E'))
        .map(str::to_owned)
        .collect()
}
