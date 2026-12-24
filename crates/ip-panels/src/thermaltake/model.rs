//! `ThermaltakePanelModelDatabase.cs`.

use ip_transport::UsbId;

/// A Thermaltake or ASRock model.
#[derive(Debug, PartialEq, Eq)]
pub struct ThermaltakeModel {
    /// Name of the C# enum value, which is what the settings file holds.
    pub enum_name: &'static str,
    /// Name shown to the user.
    pub name: &'static str,
    /// Width of the pictures in pixels.
    pub width: u32,
    /// Height of the pictures in pixels.
    pub height: u32,
    /// Vendor and product.
    pub usb: UsbId,
}

/// Every model.
pub static MODELS: [ThermaltakeModel; 2] = [
    ThermaltakeModel {
        enum_name: "ToughLiquid6Inch",
        name: "Thermaltake 6\" LCD",
        width: 1480,
        height: 720,
        usb: UsbId::new(0x264a, 0x2347),
    },
    ThermaltakeModel {
        enum_name: "AsrockPhantomGaming360LCD",
        name: "ASRock Phantom Gaming 360 LCD",
        width: 480,
        height: 480,
        usb: UsbId::new(0x26ce, 0x0a10),
    },
];

impl ThermaltakeModel {
    /// The model the settings file names; none for `Unknown`.
    #[must_use]
    pub fn from_enum_name(name: &str) -> Option<&'static Self> {
        MODELS.iter().find(|model| model.enum_name == name)
    }
}
