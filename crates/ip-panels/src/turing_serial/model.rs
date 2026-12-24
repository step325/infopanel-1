//! The serial models of `TuringPanelModelDatabase.cs` and what
//! `TuringPanelSerialTask.cs:39-70` gives to each.

use ip_frame::SectorGrid;
use ip_transport::UsbId;

/// The protocol a panel speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revision {
    /// Six byte commands and RGB565 rectangles.
    A,
    /// Blocks of 250 bytes, BGR tiles.
    C,
    /// Blocks of 250 bytes, BGRA tiles.
    E,
}

/// A serial Turing panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TuringSerialModel {
    /// 3.5", 320x480. The XuanFang 3.5" has the same identifiers and, as in the
    /// C#, is taken for this one.
    Turing35,
    /// 5", 800x480.
    Rev5Inch,
    /// 8.8" Rev 1.0, 480x1920.
    Rev8Inch,
    /// 2.1", 480x480.
    Rev2Inch,
}

/// How the changed parts of a picture are found and when to give up on them.
pub(super) struct Partials {
    pub grid: SectorGrid,
    /// With more rectangles than this the whole picture is sent.
    pub most: usize,
}

impl TuringSerialModel {
    /// Every model.
    pub const ALL: [Self; 4] = [
        Self::Turing35,
        Self::Rev5Inch,
        Self::Rev8Inch,
        Self::Rev2Inch,
    ];

    /// The name shown to the user.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Turing35 => "Turing Smart Screen 3.5\"",
            Self::Rev5Inch => "Turing Smart Screen 5\"",
            Self::Rev8Inch => "Turing Smart Screen 8.8\" Rev 1.0",
            Self::Rev2Inch => "Turing Smart Screen 2.1\"",
        }
    }

    /// The name the settings file holds (`TuringPanelModel`).
    #[must_use]
    pub const fn enum_name(self) -> &'static str {
        match self {
            Self::Turing35 => "TURING_3_5",
            Self::Rev5Inch => "REV_5INCH",
            Self::Rev8Inch => "REV_8INCH",
            Self::Rev2Inch => "REV_2INCH",
        }
    }

    /// The model with this name; none for the others, XuanFang included.
    #[must_use]
    pub fn from_enum_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|model| model.enum_name() == name)
    }

    /// Vendor and product of the port.
    #[must_use]
    pub const fn usb_id(self) -> UsbId {
        match self {
            Self::Turing35 => UsbId::new(0x1a86, 0x5722),
            Self::Rev5Inch => UsbId::new(0x1d6b, 0x0106),
            Self::Rev8Inch => UsbId::new(0x0525, 0xa4a7),
            Self::Rev2Inch => UsbId::new(0x1d6b, 0x0121),
        }
    }

    /// The model with these identifiers.
    #[must_use]
    pub fn from_usb_id(id: UsbId) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.usb_id() == id)
    }

    /// Width and height of the pictures.
    #[must_use]
    pub const fn size(self) -> (u32, u32) {
        match self {
            Self::Turing35 => (320, 480),
            Self::Rev5Inch => (800, 480),
            Self::Rev8Inch => (480, 1920),
            Self::Rev2Inch => (480, 480),
        }
    }

    /// The protocol of the model.
    #[must_use]
    pub const fn revision(self) -> Revision {
        match self {
            Self::Turing35 => Revision::A,
            Self::Rev5Inch => Revision::C,
            Self::Rev8Inch | Self::Rev2Inch => Revision::E,
        }
    }

    pub(super) fn partials(self) -> Partials {
        let (grid, most) = match self.revision() {
            Revision::A => (SectorGrid::new(20, 20, 40, 40), 76),
            Revision::C => (SectorGrid::new(20, 20, 120, 80), 30),
            Revision::E => (SectorGrid::new(32, 32, 128, 96), 38),
        };
        Partials { grid, most }
    }
}
