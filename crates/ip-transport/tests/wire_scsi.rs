//! The bytes handed to the system for SCSI. Observed with
//! `tools/oracle/transport`: the Windows ones from `ScsiPanelDevice.cs` itself,
//! the SG_IO ones from the class of the Linux port.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

use ip_transport::wire::{
    Direction, SgPointers, inquiry, parse_descriptor, parse_inquiry, sg_header, sg_outcome,
    sptd_buffer, sptd_outcome, storage_query,
};
use ip_transport::{Timeout, TransportError};

const TEN_SECONDS: Timeout = Timeout::from_millis(10_000);
const POLL: &str = "f5000000000000000000000000e10000397259bd";
const BLOCK: &str = "f50101020000000000000000002000009b019c69";

fn bytes(hex: &str) -> Vec<u8> {
    let pairs = (0..hex.len()).step_by(2);
    pairs
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

/// `head` followed by zeros up to `length`.
fn padded(head: &str, length: usize) -> Vec<u8> {
    let mut all = bytes(head);
    all.resize(length, 0);
    all
}

#[test]
fn the_pass_through_of_windows_is_that_of_the_csharp() {
    let cases = [
        (
            POLL,
            57_600,
            Direction::In,
            "38000000000014200100000000e10000",
        ),
        (
            BLOCK,
            8192,
            Direction::Out,
            "38000000000014200000000000200000",
        ),
    ];
    for (cdb, length, direction, head) in cases {
        let built = sptd_buffer(&bytes(cdb), length, direction, 0, TEN_SECONDS).unwrap();
        // Timeout 10 s, the data pointer (zero here), sense at 60, the CDB.
        let tail = format!("0a0000000000000000000000000000003c000000{cdb}");
        assert_eq!(built.to_vec(), padded(&format!("{head}{tail}"), 92));
    }
}

#[test]
fn the_data_pointer_and_the_deadline_go_where_windows_reads_them() {
    // Deduced from the layout of SCSI_PASS_THROUGH_DIRECT on x64; the C#
    // always says 10 s, a shorter deadline is rounded up to a second.
    let short = Timeout::from_millis(1500);
    let built = sptd_buffer(&[0; 6], 4, Direction::Out, 0x0102_0304_0506_0708, short).unwrap();
    assert_eq!(built[24..32], [8, 7, 6, 5, 4, 3, 2, 1]);
    assert_eq!(built[16..20], 2u32.to_le_bytes());
    let none = sptd_buffer(&[0; 6], 0, Direction::None, 0, short).unwrap();
    assert_eq!(none[8], 2);
}

#[test]
fn a_command_block_of_more_than_twenty_bytes_or_of_none_is_refused() {
    for cdb in [&[0u8; 21][..], &[]] {
        let built = sptd_buffer(cdb, 0, Direction::None, 0, TEN_SECONDS);
        assert!(matches!(built, Err(TransportError::InvalidRequest(_))));
    }
}

#[test]
fn a_status_other_than_good_carries_the_sense_data() {
    let mut buffer = sptd_buffer(&[0; 16], 8, Direction::Out, 0, TEN_SECONDS).unwrap();
    assert_eq!(sptd_outcome(&buffer), Ok(8));
    buffer[2] = 2;
    buffer[62] = 0xf5;
    buffer[72] = 0x24;
    buffer[73] = 0x01;
    let failed = TransportError::ScsiStatus {
        status: 2,
        sense_key: 5,
        asc: 0x24,
        ascq: 1,
    };
    assert_eq!(sptd_outcome(&buffer), Err(failed));
}

#[test]
fn the_storage_descriptor_gives_the_two_trimmed_strings() {
    assert_eq!(storage_query(), [0; 12]);
    let descriptor = bytes(
        "280000004000000000000000240000002d000000000000000000000000000000000000005553424c\
         4344202000204c43442050616e656c200000000000000000",
    );
    let found = parse_descriptor(&descriptor);
    assert_eq!(
        (found.vendor.as_str(), found.product.as_str()),
        ("USBLCD", "LCD Panel")
    );
    // Deduced: no offset, or one past the buffer, is an empty string.
    let found = parse_descriptor(&descriptor[..20]);
    assert_eq!((found.vendor.as_str(), found.product.as_str()), ("", ""));
}

#[test]
fn the_header_of_sg_io_is_that_of_the_linux_port() {
    let cases = [
        (
            20,
            57_600,
            Direction::In,
            "53000000fdffffff1420000000e10000",
        ),
        (20, 8192, Direction::Out, "53000000feffffff1420000000200000"),
        (6, 0, Direction::None, "53000000ffffffff0620000000000000"),
    ];
    for (cdb, length, direction, head) in cases {
        let none = SgPointers::default();
        let built = sg_header(cdb, length, direction, none, TEN_SECONDS);
        let mut expected = padded(head, 88);
        expected[40..44].copy_from_slice(&10_000u32.to_le_bytes());
        assert_eq!(built.to_vec(), expected);
    }
}

#[test]
fn the_pointers_of_sg_io_are_at_their_offsets() {
    // Deduced from `linux/sg.h`.
    let pointers = SgPointers {
        data: 0x11,
        command: 0x22,
        sense: 0x33,
    };
    let built = sg_header(6, 0, Direction::None, pointers, TEN_SECONDS);
    assert_eq!((built[16], built[24], built[32]), (0x11, 0x22, 0x33));
}

#[test]
fn sg_io_reports_status_transport_errors_and_bytes_left() {
    let mut header = [0; 88];
    header[72] = 3;
    assert_eq!(sg_outcome(&header, &[0; 32], 10), Ok(7));
    let mut sense = [0; 32];
    (sense[2], sense[12], sense[13]) = (0x02, 0x3a, 0x00);
    header[64] = 2;
    let failed = TransportError::ScsiStatus {
        status: 2,
        sense_key: 2,
        asc: 0x3a,
        ascq: 0,
    };
    assert_eq!(sg_outcome(&header, &sense, 10), Err(failed));
    header[64] = 0;
    // DID_NO_CONNECT: the disk is gone.
    header[68] = 1;
    let gone = sg_outcome(&header, &sense, 10);
    assert_eq!(gone, Err(TransportError::Disconnected));
    // DID_TIME_OUT: the deadline of the header.
    header[68] = 3;
    let late = sg_outcome(&header, &sense, 10);
    assert_eq!(late, Err(TransportError::Timeout { transferred: 7 }));
}

#[test]
fn an_inquiry_gives_the_strings_of_the_open_disk() {
    assert_eq!(inquiry(), [0x12, 0, 0, 0, 36, 0]);
    let mut reply = [0; 36];
    reply[8..16].copy_from_slice(b"USBLCD  ");
    reply[16..32].copy_from_slice(b"LCD Panel       ");
    let found = parse_inquiry(&reply);
    assert_eq!(
        (found.vendor.as_str(), found.product.as_str()),
        ("USBLCD", "LCD Panel")
    );
}
