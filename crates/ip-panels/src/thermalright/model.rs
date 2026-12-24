//! One row of the model table.

use ip_transport::UsbId;

use super::{CHIZHU_USB_ID, TROFEO_USB_ID};

/// How a model is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// USB bulk (WinUSB).
    WinUsb,
    /// HID reports.
    Hid,
    /// SCSI pass-through.
    Scsi,
}

/// What a model speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    /// `12 34 56 78`, one transfer a picture. The SCSI models carry it too, as
    /// the value the C# leaves them.
    ChiZhu,
    /// `DA DB DC DD`, packets of 512 bytes.
    Trofeo,
    /// The LY chipset. Not ported yet.
    TrofeoBulk,
    /// The LY1 chipset. Not ported yet.
    TrofeoBulkLy1,
    /// The ALi chipset. Not ported yet.
    Ali,
}

/// The form of the pictures a model takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pixels {
    /// A JPEG file.
    Jpeg,
    /// RGB565, low byte first.
    Rgb565,
    /// RGB565, high byte first.
    Rgb565BigEndian,
}

/// A Thermalright model.
#[derive(Debug, PartialEq, Eq)]
pub struct ThermalrightModel {
    /// Name of the C# enum value, which is what the settings file holds.
    pub enum_name: &'static str,
    /// Name shown to the user; several models share one.
    pub name: &'static str,
    /// Width of the pictures in pixels.
    pub width: u32,
    /// Height of the pictures in pixels.
    pub height: u32,
    /// Vendor and product; zero for the variants only an answer tells apart.
    pub usb: UsbId,
    /// How it is reached.
    pub transport: Transport,
    /// What it speaks.
    pub protocol: Protocol,
    /// What it takes.
    pub pixels: Pixels,
    /// Identifier in the answer to the init; empty if none is declared.
    pub identifier: &'static str,
    /// `PM` byte of the Trofeo answer.
    pub pm: Option<u8>,
    /// `SUB` byte that tells it from the models alike.
    pub sub: Option<u8>,
}

impl ThermalrightModel {
    /// Sets the identifier of the answer.
    pub(super) const fn identified(mut self, identifier: &'static str) -> Self {
        self.identifier = identifier;
        self
    }

    /// Sets the `SUB` byte.
    pub(super) const fn sub(mut self, sub: u8) -> Self {
        self.sub = Some(sub);
        self
    }

    /// Sets the form of the pictures.
    pub(super) const fn pixels(mut self, pixels: Pixels) -> Self {
        self.pixels = pixels;
        self
    }

    /// Sets how a model that is not on the common ChiZhu device is reached.
    pub(super) const fn reached(
        mut self,
        transport: Transport,
        protocol: Protocol,
        vendor: u16,
        product: u16,
    ) -> Self {
        self.transport = transport;
        self.protocol = protocol;
        self.usb = UsbId::new(vendor, product);
        self
    }
}

/// A JPEG model on 87AD:70DB.
pub(super) const fn chizhu(
    enum_name: &'static str,
    name: &'static str,
    width: u32,
    height: u32,
) -> ThermalrightModel {
    ThermalrightModel {
        enum_name,
        name,
        width,
        height,
        usb: CHIZHU_USB_ID,
        transport: Transport::WinUsb,
        protocol: Protocol::ChiZhu,
        pixels: Pixels::Jpeg,
        identifier: "",
        pm: None,
        sub: None,
    }
}

/// A JPEG model on the Trofeo HID device.
pub(super) const fn trofeo(
    enum_name: &'static str,
    name: &'static str,
    width: u32,
    height: u32,
    pm: u8,
) -> ThermalrightModel {
    let mut model = chizhu(enum_name, name, width, height);
    model.usb = TROFEO_USB_ID;
    model.transport = Transport::Hid;
    model.protocol = Protocol::Trofeo;
    model.pm = Some(pm);
    model
}
