//! The encrypted command packets of Turing USB and Lian Li. Every block is
//! observed: `tools/oracle/turing` runs `TuringDevice` and
//! `LianLiUsbScreenDevice` of the C# with the time overwritten. The SHA-256 of
//! the Turing packets it prints are those of analysis 05, section 3.4.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;

use common::{hex, unhex, vectors};
use ip_panels::{PanelError, lianli, turing_usb};

type Builder = fn(u8, u32, &[u8]) -> Result<[u8; 512], PanelError>;

fn check(table: &str, expected: usize, build: Builder) {
    let rows = vectors(table);
    assert_eq!(rows.len(), expected);
    for row in rows {
        let (command, time) = (row[0].parse().unwrap(), row[1].parse().unwrap());
        let packet = build(command, time, &unhex(row[2])).unwrap();
        assert_eq!(hex(&packet), row[3], "command {command} at {time}");
    }
}

#[test]
fn the_turing_packets_are_those_of_the_csharp() {
    let table = include_str!("data/cipher/turing_packets.txt");
    check(table, 17, turing_usb::command_packet);
}

#[test]
fn the_lian_li_packets_are_those_of_the_csharp() {
    let table = include_str!("data/cipher/lianli_packets.txt");
    check(table, 11, lianli::command_packet);
}

// The arguments start at byte 8 of the 500 bytes of the header.
#[test]
fn arguments_longer_than_the_header_are_refused() {
    for build in [
        turing_usb::command_packet as Builder,
        lianli::command_packet,
    ] {
        assert!(build(10, 0, &[1; 492]).is_ok());
        assert!(matches!(
            build(10, 0, &[1; 493]),
            Err(PanelError::Message(_))
        ));
    }
}
