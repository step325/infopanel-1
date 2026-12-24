//! Report descriptors. The lengths and the use of numbers were observed with
//! HidSharp 2.6.4 (`tools/oracle/transport`), whose lengths count the number
//! byte that ours leave out.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

use ip_transport::wire::{report_layout, split_report, with_number, write_whole};
use ip_transport::{ReportId, ReportLengths, TransportError};

fn bytes(hex: &str) -> Vec<u8> {
    let pairs = (0..hex.len()).step_by(2);
    pairs
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

fn check(hex: &str, sharp: (usize, usize, usize), numbered: bool) {
    let layout = report_layout(&bytes(hex));
    let data = |length: usize| length.saturating_sub(1);
    let expected = ReportLengths {
        input: data(sharp.0),
        output: data(sharp.1),
        feature: data(sharp.2),
    };
    assert_eq!(
        (layout.lengths, layout.numbered),
        (expected, numbered),
        "{hex}"
    );
}

#[test]
fn lengths_are_those_hidsharp_gives() {
    let unnumbered = "0600ff0901a1010902150026ff007508960002810209039102c0";
    check(unnumbered, (513, 513, 0), false);
    let feature = "0600ff0901a1017508960004090281020903910295080904b102c0";
    check(feature, (1025, 1025, 9), false);
    let numbered = "0600ff0901a10185017508953f09028102850275089610000903910285037501950909048102c0";
    check(numbered, (64, 17, 0), true);
    let bits = "05010906a101750195088102750895068100750195059102750395019103c0";
    check(bits, (8, 2, 0), false);
}

// Deduced from HID 1.11 §6.2.2.7: push and pop keep the global items, which
// HidSharp 2.6.4 does not support.
#[test]
fn push_and_pop_keep_the_size_and_the_count() {
    let layout = report_layout(&bytes("750895408102a4953c9102b49102c0"));
    assert_eq!(layout.lengths.input, 64);
    assert_eq!(layout.lengths.output, 64 + 60);
}

#[test]
fn a_cut_descriptor_gives_what_was_read() {
    let layout = report_layout(&bytes("750895408102963f"));
    assert_eq!(layout.lengths.input, 64);
    assert_eq!(
        report_layout(&[0xfe, 0x40]).lengths,
        ReportLengths::default()
    );
}

// The number byte of `hidapi`: in front of what is written, and of what is read
// only for a device with numbered reports.
#[test]
fn the_number_byte_is_added_and_taken_away() {
    let two = ReportId::from_number_byte(2);
    assert_eq!(with_number(two, &[7, 8]), [2, 7, 8]);
    assert_eq!(with_number(ReportId::Unnumbered, &[7]), [0, 7]);
    assert_eq!(split_report(true, &[2, 7]), (two, &[7][..]));
    assert_eq!(
        split_report(false, &[2, 7]),
        (ReportId::Unnumbered, &[2, 7][..])
    );
    assert_eq!(split_report(true, &[]), (ReportId::Unnumbered, &[][..]));
}

/// Takes at most `room` bytes of each write, and keeps what it was given.
struct Sink {
    room: usize,
    writes: Vec<Vec<u8>>,
}

impl std::io::Write for Sink {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.writes.push(data.to_vec());
        Ok(data.len().min(self.room))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// `WriteFile` of Windows wants the length of the longest output report, number
// byte included; `hidapi` 2.6.7 pads with zeros in the same way (read in its
// source, `windows_native/mod.rs`).
#[test]
fn a_report_is_one_write_as_long_as_the_longest_one() {
    let mut sink = Sink {
        room: 64,
        writes: Vec::new(),
    };
    assert_eq!(write_whole(&mut sink, &[0, 7, 8], 4), Ok(()));
    assert_eq!(write_whole(&mut sink, &[0, 7, 8], 0), Ok(()));
    assert_eq!(sink.writes, [vec![0, 7, 8, 0, 0], vec![0, 7, 8]]);
}

#[test]
fn a_report_only_partly_taken_is_a_short_write() {
    let mut sink = Sink {
        room: 2,
        writes: Vec::new(),
    };
    let cut = write_whole(&mut sink, &[0, 7, 8], 4);
    let expected = TransportError::ShortWrite {
        expected: 2,
        written: 1,
    };
    assert_eq!(cut, Err(expected));
    assert_eq!(sink.writes.len(), 1);
}
