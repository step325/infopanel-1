//! Reading of `data/ms9132`.

use ip_transport::FakeDevice;

fn file(name: &str) -> &'static str {
    match name {
        "ds339.txt" => include_str!("../data/ms9132/ds339.txt"),
        "vmax.txt" => include_str!("../data/ms9132/vmax.txt"),
        "linux.txt" => include_str!("../data/ms9132/linux.txt"),
        _ => include_str!("../data/ms9132/edid.txt"),
    }
}

/// The transfers and waits of one case, waits in a row added up. What the C#
/// says of the opening and closing of its handles is left out.
pub fn case(name: &str, wanted: &str) -> Vec<String> {
    let start = format!("case {wanted}");
    let lines = file(name).lines().skip_while(|line| *line != start);
    let lines = lines.skip(1).take_while(|line| !line.starts_with("case "));
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        let other = ["claim", "configuration", "release", "close", "name"];
        if other.iter().any(|word| line.starts_with(word)) {
            continue;
        }
        let waited = |line: &str| line.strip_prefix("sleep ")?.parse::<u64>().ok();
        match (kept.last().and_then(|last| waited(last)), waited(line)) {
            (Some(before), Some(more)) => {
                *kept.last_mut().unwrap() = format!("sleep {}", before + more);
            }
            _ => kept.push(line.to_owned()),
        }
    }
    assert!(!kept.is_empty(), "no case {wanted} in {name}");
    kept
}

fn unhex(text: &str) -> Vec<u8> {
    let pairs = (0..text.len() / 2).map(|at| &text[at * 2..at * 2 + 2]);
    pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect()
}

/// The EDID block the oracle names.
pub fn edid(name: &str) -> Vec<u8> {
    let start = format!("edid {name} ");
    let mut lines = file("edid.txt").lines();
    let found = lines.find_map(|line| line.strip_prefix(&start)).unwrap();
    unhex(found.split(' ').next().unwrap())
}

/// What the bridge answers to one report: the request echoed, four bytes of the
/// EDID for a read of it, and a panel connected for register 00 32.
fn reply(report: &[u8], edid: &[u8]) -> [u8; 8] {
    let mut reply = [0; 8];
    reply[..3].copy_from_slice(&report[..3]);
    if report[0] == 0xb5 && report[1] == 0xc0 {
        let at = usize::from(report[2]);
        reply[3..7].copy_from_slice(&edid[at..at + 4]);
    }
    if report[..3] == [0xb5, 0x00, 0x32] {
        reply[3] = 1;
    }
    reply
}

/// The reads of the EDID that tell the panels apart, before anything is written.
pub const PROBE: [u8; 5] = [0x00, 0x04, 0x34, 0x38, 0x3c];

/// Queues the answers to the probe and to every report of `lines` that is read
/// back.
pub fn queue(panel: &FakeDevice, edid: &[u8], lines: &[String]) {
    queue_as(panel, edid, edid, lines);
}

/// The same, the probe reading another block than the startup.
pub fn queue_as(panel: &FakeDevice, probed: &[u8], edid: &[u8], lines: &[String]) {
    for offset in PROBE {
        panel.push_read(&reply(&[0xb5, 0xc0, offset], probed));
    }
    queue_startup(panel, edid, lines);
}

/// The answers to every report of `lines` that is read back.
pub fn queue_startup(panel: &FakeDevice, edid: &[u8], lines: &[String]) {
    for pair in lines.windows(2) {
        if let (Some(report), "get") = (pair[0].strip_prefix("set 00"), pair[1].as_str()) {
            panel.push_read(&reply(&unhex(report), edid));
        }
    }
}

/// The journal after the probe, whose reads are checked.
pub fn without_probe(lines: Vec<String>) -> Vec<String> {
    for (at, offset) in PROBE.iter().enumerate() {
        let read = format!("set 00b5c0{offset:02x}0000000000");
        assert_eq!(lines[at * 3..at * 3 + 3], [&read, "get", "sleep 3"]);
    }
    lines[PROBE.len() * 3..].to_vec()
}
