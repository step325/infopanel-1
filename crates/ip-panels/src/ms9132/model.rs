//! The two panels and the variants of their protocol.

use ip_frame::Dimming;
use ip_transport::Timeout;

/// Which panel is behind the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ms9132Kind {
    /// Jonsbo DS339.
    Ds339,
    /// VMAX 4.6".
    Vmax46,
}

impl Ms9132Kind {
    /// Name of the model.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ds339 => "Jonsbo DS339",
            Self::Vmax46 => "VMAX 4.6\" LCD",
        }
    }

    pub(super) const fn max_fps(self) -> u32 {
        match self {
            Self::Ds339 => 60,
            Self::Vmax46 => 30,
        }
    }

    /// Deadline of one block of a picture.
    pub(super) const fn write_timeout(self) -> Timeout {
        match self {
            Self::Ds339 => Timeout::from_millis(5000),
            Self::Vmax46 => Timeout::from_millis(1000),
        }
    }

    /// How the brightness is applied to BGR pictures.
    pub(super) const fn dimming(self) -> Dimming {
        match self {
            Self::Ds339 => Dimming::Truncate,
            Self::Vmax46 => Dimming::UpTo99,
        }
    }
}

/// Format of the pixels on the bulk endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ms9132Pixels {
    /// Three bytes, as the capture of the original application.
    Bgr888,
    /// Two bytes, as the Linux port, with a DS339 verified on hardware.
    Uyvy,
}

/// Which startup sequence is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ms9132Startup {
    /// The capture replayed by the Windows program.
    Windows,
    /// The short one of the Linux port, verified on a DS339. The VMAX has none
    /// of its own and keeps that of Windows.
    Linux,
}

/// The protocol followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ms9132Variant {
    /// Format of the pixels.
    pub pixels: Ms9132Pixels,
    /// Startup sequence.
    pub startup: Ms9132Startup,
}

impl Ms9132Variant {
    /// The Windows program.
    pub const WINDOWS: Self = Self {
        pixels: Ms9132Pixels::Bgr888,
        startup: Ms9132Startup::Windows,
    };

    /// The DS339 of the Linux port.
    pub const LINUX_DS339: Self = Self {
        pixels: Ms9132Pixels::Uyvy,
        startup: Ms9132Startup::Linux,
    };

    /// The startup `kind` really has.
    pub(super) fn startup_of(self, kind: Ms9132Kind) -> Ms9132Startup {
        match kind {
            Ms9132Kind::Ds339 => self.startup,
            Ms9132Kind::Vmax46 => Ms9132Startup::Windows,
        }
    }
}
