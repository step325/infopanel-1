//! Thermaltake and ASRock against `ThermaltakeHidDevice.cs`, observed by
//! `tools/oracle/thermaltake`. A new family: no test covers any of it.
#![cfg(feature = "thermaltake")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tt;

use std::time::Duration;

use ip_panels::thermaltake::{MODELS, command_packet, device_id, device_location, discover};
use ip_transport::WallTime;
use tt::{Bench, PATH, bytes, hex, info, journal, parts, trimmed, undated};

const SESSIONS: &str = include_str!("data/thermaltake/sessions.txt");
const PATHS: &str = include_str!("data/thermaltake/paths.txt");
const TABLE: &str = include_str!("data/thermaltake/models.txt");

#[test]
fn every_command_of_the_original_is_built_byte_for_byte() {
    let mut commands = 0;
    for line in SESSIONS.lines().filter(|l| l.starts_with("C ")) {
        let report = bytes(line.split(' ').nth(3).unwrap());
        let (command, number, date, body) = parts(&report);
        let ours = command_packet(&command, number, date, body.as_deref());
        assert_eq!(ours.len(), 1024);
        assert_eq!(hex(&trimmed(&ours)), hex(&report), "{command} {number}");
        commands += 1;
    }
    assert_eq!(commands, 22);
}

#[test]
fn the_two_commands_of_the_handshake_of_the_analysis() {
    let conn = command_packet("POST conn 1", 100, 1_700_000_000_000, None);
    assert_eq!(conn[..3], [0x5a, 0, 0x37]);
    assert_eq!(conn[53..56], [0x8b, 0x5a, 0]);
    let body = Some(r#"{"enable":true}"#);
    let enable = command_packet("POST realtimeDisplay 1", 101, 1_700_000_000_000, body);
    assert_eq!(enable[2], 0x75);
    assert_eq!(enable[115..118], [0x64, 0x5a, 0]);
}

fn replay(case: &str) {
    let mut lines = case.lines();
    let name = lines.next().unwrap();
    let mut bench = Bench::new();
    // Room for the deadlines of the original, which bounds nothing.
    bench.exit_budget = Duration::from_secs(60);
    // A date of 13 digits, as that of every run of the original.
    bench.clock.set_wall_time(WallTime {
        unix_millis: 1_700_000_000_000,
        ..WallTime::default()
    });
    let (mut pictures, mut expected, mut greeted) = (Vec::new(), Vec::new(), false);
    for line in lines {
        match line.split_once(' ') {
            Some(("reply", reply)) => bench.panel.push_read(&bytes(reply)),
            Some(("picture", length)) => pictures.push(length.parse().unwrap()),
            Some(("result", result)) => greeted = result == "True",
            Some(_) => expected.push(undated(line)),
            None => assert_eq!(line, "closing"),
        }
    }
    let opened = bench.open();
    assert_eq!(opened.is_ok(), greeted, "{name}");
    if let Ok(mut session) = opened {
        for length in pictures {
            bench.encoder.sized(length);
            bench.send(session.as_mut()).unwrap();
        }
        session.close(&bench.context().farewell()).unwrap();
    }
    let ours: Vec<String> = journal(&bench).iter().map(|l| undated(l)).collect();
    assert_eq!(ours, expected, "{name}");
}

#[test]
fn sessions_match_the_original() {
    let all = SESSIONS.strip_prefix("case ").unwrap().split("\ncase ");
    assert_eq!(all.map(replay).count(), 9);
}

#[test]
fn the_date_is_that_of_the_clock_and_each_command_waits_50_ms() {
    let bench = Bench::new();
    bench.clock.set_wall_time(WallTime {
        unix_millis: 1_700_000_000_000,
        ..WallTime::default()
    });
    drop(bench.greeted());
    let dates: Vec<u64> = bench.reports().iter().map(|r| parts_of(r).2).collect();
    assert_eq!(dates, [1_700_000_000_000, 1_700_000_000_050]);
    assert_eq!(bench.clock.sleeps(), [Duration::from_millis(50); 2]);
}

fn parts_of(packet: &[u8]) -> (String, u32, u64, Option<String>) {
    parts(&trimmed(packet))
}

#[test]
fn every_opening_numbers_its_commands_from_100() {
    let bench = Bench::new();
    let mut driver = bench.driver_saved(tt::DEVICE_ID);
    for _ in 0..2 {
        bench.panel.push_read(&tt::accepted());
        bench.panel.push_read(&tt::accepted());
        let settings = ip_panels::PanelSettings::default();
        drop(ip_panels::PanelDriver::open(&mut driver, settings, bench.context()).ok());
    }
    let numbers: Vec<u32> = bench.reports().iter().map(|r| parts_of(r).1).collect();
    assert_eq!(numbers, [100, 101, 100, 101]);
}

#[test]
fn the_models_and_the_paths_are_read_as_the_original_does() {
    let ours: Vec<String> = MODELS
        .iter()
        .map(|m| {
            let (usb, name) = (m.usb, m.enum_name);
            let size = format!("{};{}", m.width, m.height);
            format!(
                "{name};{};{size};{:04x};{:04x}",
                m.name, usb.vendor, usb.product
            )
        })
        .collect();
    assert_eq!(ours, TABLE.lines().collect::<Vec<_>>());
    for line in PATHS.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        assert_eq!(device_id(fields[0]), fields[1], "{line}");
        assert_eq!(device_location(fields[0]), fields[2], "{line}");
    }
}

#[test]
fn the_search_keeps_the_interfaces_with_reports_of_1025_bytes() {
    let bench = Bench::new();
    let mut short = info("short");
    short.report_lengths = short.report_lengths.map(|mut lengths| {
        lengths.output = 1023;
        lengths
    });
    let mut other = info("other");
    other.usb_id = None;
    bench.enumerator.set_devices(vec![short, other, info(PATH)]);
    let found = discover(&mut bench.links()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].model.enum_name, "ToughLiquid6Inch");
    assert_eq!(found[0].device_id, r"vid_264a&pid_2347\7&1a2b&0&0000");
    assert_eq!(found[0].location, "7&1a2b&0&0000");
}
