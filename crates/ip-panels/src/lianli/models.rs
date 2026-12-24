//! `LianLiPanelModelDatabase.cs`. The clear layers are the PNG files that Skia
//! writes for the C#, saved by `tools/oracle/turing`.

use crate::DesUsbModel;

const fn row(
    enum_name: &'static str,
    name: &'static str,
    product: u16,
    size: (u32, u32),
    clear_layer: &'static [u8],
) -> DesUsbModel {
    let mut model = DesUsbModel::new(enum_name, name, product, size);
    model.clear_layer = Some(clear_layer);
    model
}

/// Every known Lian Li screen.
#[rustfmt::skip]
pub const MODELS: [DesUsbModel; 4] = [
    row("UniversalScreen88Inch", "Lian Li Universal Screen 8.8\"", 0xa088, (480, 1920),
        include_bytes!("assets/clear-480x1920.png")),
    row("UniversalScreen92Inch", "Lian Li Universal Screen 9.2\"", 0xa092, (464, 1920),
        include_bytes!("assets/clear-464x1920.png")),
    row("HydroShiftIIOledCurve", "Lian Li HydroShift II OLED Curve", 0xa068, (2288, 1080),
        include_bytes!("assets/clear-2288x1080.png")),
    row("HydroShiftIILcd", "Lian Li HydroShift II LCD", 0xa034, (480, 480),
        include_bytes!("assets/clear-480x480.png")),
];
