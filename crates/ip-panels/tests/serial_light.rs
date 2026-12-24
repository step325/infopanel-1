//! The brightness message of every level, observed from the DLL of the Windows
//! program by `tools/oracle/turing-serial`.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{PanelDriver, PanelSettings};
use serial_bench::{Bench, greeting, writes};

const MODELS: [(&str, TuringSerialModel); 3] = [
    ("a", TuringSerialModel::Turing35),
    ("c", TuringSerialModel::Rev5Inch),
    ("e", TuringSerialModel::Rev8Inch),
];

/// The length and the used bytes of every message the oracle saw.
fn observed(revision: &str, what: &str) -> (usize, Vec<u8>) {
    let text = include_str!("data/turing_serial/light.txt");
    let start = format!("{revision} {what} ");
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix(&start))
        .unwrap();
    let (length, hex) = line.split_once(' ').unwrap();
    let mut data: Vec<u8> = (0..hex.len() / 2)
        .map(|at| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap())
        .collect();
    let length = length.parse().unwrap();
    data.resize(length, 0);
    (length, data)
}

#[test]
fn every_level_has_the_message_of_the_library() {
    for (revision, model) in MODELS {
        let bench = Bench::new(model);
        let mut session = bench.open();
        for level in 0..=100 {
            session.set_brightness(level, bench.context()).unwrap();
            let sent = writes(&bench.port).pop().unwrap();
            assert_eq!(
                sent,
                observed(revision, &level.to_string()).1,
                "{revision} {level}"
            );
        }
    }
}

#[test]
fn the_screen_is_turned_on_at_the_opening_and_off_at_the_end() {
    for (revision, model) in MODELS {
        let bench = Bench::new(model);
        bench.greet(greeting(model));
        let session = bench
            .driver()
            .open(PanelSettings::with_brightness(40), bench.context())
            .ok()
            .unwrap();
        session.close(&bench.context().farewell()).unwrap();
        let sent = writes(&bench.port);
        let greetings = usize::from(model != TuringSerialModel::Turing35);
        assert_eq!(sent.len(), greetings + 3, "{revision}");
        assert_eq!(sent[greetings], observed(revision, "on").1);
        assert_eq!(sent[greetings + 1], observed(revision, "40").1);
        assert_eq!(sent[greetings + 2], observed(revision, "off").1);
    }
}
