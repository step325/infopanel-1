//! The time and date the packets carry. The expected values are the expressions
//! of the C# evaluated at fixed instants by `tools/oracle/turing`; that both
//! take the local time is observed in its sessions.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;

use common::{unhex, vectors};
use des::{Bench, answer, level, plain, red};
use ip_panels::PanelSession;
use ip_transport::{FakeDevice, Operation, WallTime};

struct Instant {
    start: WallTime,
    now: WallTime,
    turing: u32,
    lian_li: u32,
    date: Vec<u8>,
}

fn instants() -> Vec<Instant> {
    let rows = vectors(include_str!("data/cipher/times.txt")).into_iter();
    let wall = |millis: &str, offset: &str| WallTime {
        unix_millis: millis.parse().unwrap(),
        utc_offset_seconds: offset.parse().unwrap(),
    };
    rows.map(|row| Instant {
        start: wall(row[0], row[1]),
        now: wall(row[2], row[3]),
        turing: row[4].parse().unwrap(),
        lian_li: row[5].parse().unwrap(),
        date: unhex(row[6]),
    })
    .collect()
}

/// Time field and arguments of the first and of the last `command` written,
/// with the instant of the write.
fn written(panel: &FakeDevice, command: u8) -> Vec<(u32, [u8; 8], u64)> {
    let records = panel.records();
    let packets = records.iter().filter_map(|record| {
        let Operation::BulkWrite { data, .. } = &record.operation else {
            return None;
        };
        let clear = plain(data).filter(|clear| clear[0] == command)?;
        let time = u32::from_le_bytes(clear[4..8].try_into().unwrap());
        let at = u64::try_from(record.at.as_millis()).unwrap();
        Some((time, clear[8..16].try_into().unwrap(), at))
    });
    packets.collect()
}

/// Sends one frame at the instant `wall` and returns how long after it the
/// command left.
fn send_at(bench: &Bench, session: &mut dyn PanelSession, wall: WallTime) -> (u32, u32) {
    bench.clock.set_wall_time(wall);
    let set = u64::try_from(ip_transport::Clock::now(&bench.clock).as_millis()).unwrap();
    answer(&bench.panel, Some(&level(0)));
    session.send(&red(480, 1920), bench.context()).unwrap();
    let (time, _, at) = *written(&bench.panel, 101).last().unwrap();
    // The header is built before the 10 ms of the flush, as in the C#.
    (time, u32::try_from(at - set - 10).unwrap())
}

#[test]
fn a_turing_command_carries_the_local_time_of_day() {
    for instant in instants() {
        let bench = Bench::new(false);
        let mut session = bench.open().ok().unwrap();
        let (time, after) = send_at(&bench, session.as_mut(), instant.now);
        assert_eq!(time, instant.turing + after);
    }
}

// `AppStartTime`: local midnight of the day before the program started.
#[test]
fn a_lian_li_command_counts_from_the_day_before_the_first_one() {
    for instant in instants() {
        let bench = Bench::new(true);
        bench.clock.set_wall_time(instant.start);
        let mut session = bench.open().ok().unwrap();
        let (time, after) = send_at(&bench, session.as_mut(), instant.now);
        assert_eq!(time, instant.lian_li + after);
    }
}

#[test]
fn the_clock_of_a_lian_li_is_set_to_the_local_date() {
    for instant in instants() {
        let bench = Bench::new(true);
        // The clock command is built 630 ms after the start of the handshake
        // (the syncs, their flushes and their waits) and leaves 10 ms later.
        let early = WallTime {
            unix_millis: instant.now.unix_millis - 630,
            ..instant.now
        };
        bench.clock.set_wall_time(early);
        bench.open().ok().unwrap();
        let (_, args, at) = written(&bench.panel, 51)[0];
        assert_eq!(at, 640);
        assert_eq!(args[..], instant.date[..]);
    }
}
