//! The USB rows of `TuringPanelModelDatabase.cs`.

use crate::DesUsbModel;

const fn row(
    enum_name: &'static str,
    name: &'static str,
    product: u16,
    size: (u32, u32),
) -> DesUsbModel {
    DesUsbModel::new(enum_name, name, product, size)
}

/// Every Turing model driven over bulk USB.
#[rustfmt::skip]
pub const MODELS: [DesUsbModel; 7] = [
    row("REV_88INCH_USB", "Turing Smart Screen 8.8\" Rev 1.1", 0x0088, (480, 1920)),
    row("REV_8INCH_USB", "Turing Smart Screen 8\"", 0x0080, (800, 1280)),
    row("REV_92INCH_USB", "Turing Smart Screen 9.2\"", 0x0092, (464, 1920)),
    row("REV_46INCH_USB", "Turing Smart Screen 4.6\"", 0x0046, (320, 960)),
    row("REV_5INCH_USB", "Turing Smart Screen 5\"", 0x0050, (720, 1280)),
    row("REV_16INCH_USB", "Turing Smart Screen 1.6\"", 0x0016, (400, 400)),
    row("REV_21INCH_USB", "Turing Smart Screen 2.1\"", 0x0021, (480, 480)),
];
