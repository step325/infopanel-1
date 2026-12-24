//! `SENSOR_READING_TYPE` of HWiNFO.

/// Quantity measured by an HWiNFO reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwInfoKind {
    /// No type.
    None,
    /// Temperature.
    Temperature,
    /// Voltage.
    Voltage,
    /// Fan speed.
    Fan,
    /// Electric current.
    Current,
    /// Power.
    Power,
    /// Clock frequency.
    Frequency,
    /// Usage.
    Usage,
    /// Anything else HWiNFO calls "other".
    Other,
    /// A number this program does not know.
    Unknown,
}

impl HwInfoKind {
    pub(crate) fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Temperature,
            2 => Self::Voltage,
            3 => Self::Fan,
            4 => Self::Current,
            5 => Self::Power,
            6 => Self::Frequency,
            7 => Self::Usage,
            8 => Self::Other,
            _ => Self::Unknown,
        }
    }

    /// The name the C# program shows.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Temperature => "Temperature",
            Self::Voltage => "Voltage",
            Self::Fan => "Fan",
            Self::Current => "Current",
            Self::Power => "Power",
            Self::Frequency => "Frequency",
            Self::Usage => "Usage",
            Self::Other => "Other",
            Self::Unknown => "Unknown",
        }
    }
}
