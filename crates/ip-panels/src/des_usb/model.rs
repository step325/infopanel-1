//! One row of a model database.

use ip_transport::{DeviceInfo, TransportKind, UsbId};

/// Vendor of every panel of the two families.
const VENDOR: u16 = 0x1cbe;

/// A model of Turing USB or Lian Li panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesUsbModel {
    /// Name of the C# enum value, which is what the settings file holds.
    pub enum_name: &'static str,
    /// Name shown to the user.
    pub name: &'static str,
    /// Product identifier.
    pub product: u16,
    /// Native width in pixels.
    pub width: u32,
    /// Native height in pixels.
    pub height: u32,
    /// The transparent PNG of the panel size, for the families that clear
    /// their picture layer at the start.
    pub(crate) clear_layer: Option<&'static [u8]>,
}

impl DesUsbModel {
    pub(crate) const fn new(
        enum_name: &'static str,
        name: &'static str,
        product: u16,
        (width, height): (u32, u32),
    ) -> Self {
        Self {
            enum_name,
            name,
            product,
            width,
            height,
            clear_layer: None,
        }
    }

    /// Vendor and product of the model.
    #[must_use]
    pub const fn usb_id(&self) -> UsbId {
        UsbId::new(VENDOR, self.product)
    }

    /// Whether a listed device carries the identifiers of this model.
    pub(crate) fn is(&self, info: &DeviceInfo) -> bool {
        info.kind == TransportKind::Bulk && info.usb_id == Some(self.usb_id())
    }
}
