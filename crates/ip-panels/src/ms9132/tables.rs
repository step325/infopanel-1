//! The sequences of feature reports, as data: the opcode and its arguments,
//! completed with zeros to 8 bytes.

use super::{Mode, Ms9132Kind, Ms9132Pixels};

/// One report, without the report number.
pub(super) type Report = [u8; 8];

const fn report<const N: usize>(bytes: [u8; N]) -> Report {
    let mut out = [0; 8];
    let mut at = 0;
    while at < N {
        out[at] = bytes[at];
        at += 1;
    }
    out
}

/// `B5`, the reading of a register.
const fn read(high: u8, low: u8) -> Report {
    report([0xb5, high, low])
}

/// Register 00 32: whether a panel is connected.
pub(super) const STATUS: Report = read(0x00, 0x32);
pub(super) const POWER_OFF: Report = report([0xa6, 0x07]);
/// The bridge accepts pictures from here on.
pub(super) const ACCEPT: Report = report([0xa6, 0x04, 0x01]);
/// Repeated by the VMAX before [`ACCEPT`].
pub(super) const PULSE: Report = read(0xc5, 0x57);

/// The EDID, four bytes at a time.
pub(super) const fn edid_read(offset: u8) -> Report {
    read(0xc0, offset)
}

/// Power up and registers of the DS339, before the EDID (`MSD:50-74`).
const DS339_HEAD: [Report; 24] = [
    read(0xff, 0x00),
    read(0xf0, 0x00),
    read(0x00, 0x31),
    read(0x00, 0x30),
    read(0xf4, 0x39),
    report([0xf5, 0x00, 0x1f, 0xe0]),
    report([0xf5, 0x00, 0x1f, 0xe8]),
    report([0xf5, 0x00, 0x1f, 0xf0]),
    report([0xf5, 0x00, 0x1f, 0xf8]),
    report([0xa6, 0x07, 0x01, 0x02]),
    read(0xc4, 0x54),
    report([0xa6, 0x05, 0x00]),
    read(0xc5, 0x55),
    read(0xf0, 0x05),
    report([0xb6, 0xf0, 0x05, 0x20]),
    report([0xc5, 0xb0, 0x00]),
    report([0xc6, 0xb0, 0xdf]),
    report([0xc5, 0xa0, 0x00]),
    report([0xc6, 0xa0, 0xe4]),
    report([0xc5, 0xa0, 0x00]),
    report([0xc6, 0xa0, 0xf0]),
    read(0xf0, 0x16),
    report([0xb6, 0xf0, 0x16, 0x00]),
    STATUS,
];

/// The VMAX reads one register more and leaves the output off (`VD:20-46`).
const VMAX_HEAD: [Report; 25] = [
    read(0xff, 0x00),
    read(0xf0, 0x00),
    read(0x00, 0x31),
    read(0x00, 0x30),
    read(0xf2, 0x42),
    read(0xf4, 0x39),
    report([0xf5, 0x00, 0x1f, 0xe0]),
    report([0xf5, 0x00, 0x1f, 0xe8]),
    report([0xf5, 0x00, 0x1f, 0xf0]),
    report([0xf5, 0x00, 0x1f, 0xf8]),
    report([0xa6, 0x07, 0x01, 0x02]),
    read(0xc4, 0x54),
    report([0xa6, 0x05, 0x00]),
    read(0xc5, 0x55),
    read(0xf0, 0x05),
    report([0xb6, 0xf0, 0x05, 0x00]),
    report([0xc5, 0xb0, 0x00]),
    report([0xc6, 0xb0, 0xdf]),
    report([0xc5, 0xa0, 0x00]),
    report([0xc6, 0xa0, 0xe4]),
    report([0xc5, 0xa0, 0x00]),
    report([0xc6, 0xa0, 0xf0]),
    read(0xf0, 0x16),
    report([0xb6, 0xf0, 0x16, 0x00]),
    STATUS,
];

pub(super) const fn head(kind: Ms9132Kind) -> &'static [Report] {
    match kind {
        Ms9132Kind::Ds339 => &DS339_HEAD,
        Ms9132Kind::Vmax46 => &VMAX_HEAD,
    }
}

/// Input and output format of a mode (`MSD:326-339`).
pub(super) fn mode_block(mode: Mode, pixels: Ms9132Pixels) -> [Report; 7] {
    // Every mode of the table fits 16 bits.
    let [_, _, w1, w0] = mode.width.to_be_bytes();
    let [_, _, h1, h0] = mode.height.to_be_bytes();
    let color = match pixels {
        Ms9132Pixels::Bgr888 => 0x11,
        Ms9132Pixels::Uyvy => 0x22,
    };
    [
        read(0xf4, 0x39),
        report([0xa6, 0x03, 0x03]),
        read(0xc5, 0x58),
        report([0xa6, 0x01, w1, w0, h1, h0, color]),
        read(0xc5, 0x56),
        report([0xa6, 0x02, mode.vic, 0x00, w1, w0, h1, h0]),
        read(0xc5, 0x57),
    ]
}

/// Turns the output of the DS339 on, after two pictures (`MSD:80-86`).
pub(super) const ENABLE_VIDEO: [Report; 4] = [
    read(0xf0, 0x05),
    report([0xb6, 0xf0, 0x05, 0x30]),
    report([0xa6, 0x05, 0x01]),
    read(0xc5, 0x55),
];

/// The screen switch of the VMAX (`VD:367-373`).
pub(super) const fn screen_switch(on: bool) -> [Report; 4] {
    let (control, video) = if on { (0x10, 0x01) } else { (0, 0) };
    [
        read(0xf0, 0x05),
        report([0xb6, 0xf0, 0x05, control]),
        report([0xa6, 0x05, video]),
        read(0xc5, 0x55),
    ]
}

/// Milliseconds left after a report (`MSD:290-303`, `VD:272-293`).
pub(super) const fn delay(kind: Ms9132Kind, report: &Report) -> u64 {
    match (kind, report) {
        (Ms9132Kind::Ds339, [0xa6, 0x07, ..]) => 105,
        (Ms9132Kind::Ds339, [0xa6, 0x05 | 0x03 | 0x01, ..]) => 15,
        (Ms9132Kind::Ds339, [0xa6, 0x02, ..]) => 25,
        (Ms9132Kind::Vmax46, [0xa6, 0x07, 0x01, ..]) => 105,
        (Ms9132Kind::Vmax46, [0xa6, 0x05, 0x00, ..]) => 15,
        (_, [0xb5, 0x00, 0x32, ..]) => 108,
        (Ms9132Kind::Ds339, _) => 3,
        (Ms9132Kind::Vmax46, _) => 1,
    }
}

/// The whole startup of the Linux port, each report with its wait; nothing is
/// read back.
pub(super) fn linux_startup(mode: Mode, pixels: Ms9132Pixels) -> [(Report, u64); 7] {
    let block = mode_block(mode, pixels);
    [
        (report([0xa6, 0x07, 0x01, 0x02]), 150),
        (report([0xa6, 0x05, 0x00]), 30),
        (block[1], 30),
        (block[3], 30),
        (block[5], 30),
        (ACCEPT, 30),
        (report([0xa6, 0x05, 0x01]), 200),
    ]
}
