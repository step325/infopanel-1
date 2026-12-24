//! What the fakes of the decision table answer.

use ip_panels::ms9132::Ms9132Kind;
use ip_transport::{DeviceOpener, FakeDevice, ReportId, Timeout, TransportError};

use super::table::hid;
use super::{Bench, case, edid, queue, queue_startup};

/// The block of the oracle, or for `WxH` that of the DS339 with that size.
pub fn block_of(name: &str) -> Vec<u8> {
    let sized = name
        .split_once('x')
        .filter(|_| name.starts_with(char::is_numeric));
    let Some((width, height)) = sized else {
        return edid(name);
    };
    let mut block = edid("ds339");
    for (at, side) in [(0x38, width), (0x3b, height)] {
        let side: u32 = side.parse().unwrap();
        block[at] = side as u8;
        block[at + 2] = block[at + 2] & 0x0f | (side >> 4) as u8 & 0xf0;
    }
    block
}

/// Queues what the fake with this EDID answers to a driver of `kind`.
pub fn replies(fake: &FakeDevice, block: &str, kind: Ms9132Kind) {
    // The startup of the panel the block is of, else of the driver.
    let startup = startup_of(match block {
        "ds339" => Ms9132Kind::Ds339,
        "vmax" => Ms9132Kind::Vmax46,
        _ => kind,
    });
    // A probe that gets no reply, the startup then reading a DS339 or a VMAX.
    let mute = match block {
        "silent" => Some("ds339"),
        "mute-vmax" => Some("vmax"),
        _ => None,
    };
    if let Some(read) = mute {
        fake.push_read_error(TransportError::Timeout { transferred: 0 });
        queue_startup(fake, &edid(read), &startup);
    } else {
        queue(fake, &block_of(block), &startup);
    }
}

pub fn drain(bench: &Bench, n: usize, fake: &FakeDevice) {
    let info = hid(n as u8, "", "-");
    let timeout = Timeout::from_millis(1);
    let mut channel = bench.opener.clone().open_hid(&info, timeout).unwrap();
    while fake.remaining_replies() > 0 {
        let _ = channel.get_feature(ReportId::Unnumbered, &mut [0; 8], timeout);
    }
}

fn startup_of(kind: Ms9132Kind) -> Vec<String> {
    match kind {
        Ms9132Kind::Ds339 => case("ds339.txt", "native"),
        Ms9132Kind::Vmax46 => case("vmax.txt", "default"),
    }
}

/// Whether what a fake got after the first `from` sends is nothing but reads of
/// the EDID. More than a probe is a bridge taken.
pub fn only_probed(fake: &FakeDevice, from: usize) -> bool {
    let sent = fake.sent().split_off(from);
    if sent.len() > 5 {
        return false;
    }
    let reads = sent.iter().all(|report| report.starts_with(&[0xb5, 0xc0]));
    assert!(reads, "not a read of the EDID: {sent:02x?}");
    true
}
