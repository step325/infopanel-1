//! A property as a place to read into and write from, with the rule of its C# setter.

use ip_dotnet::{XmlValueError, is_valid_date_format, xml};

use super::{SensorType, SensorValueType};

const CALENDAR_DEFAULT: &str = "dd/MM/yyyy";

/// Why a value was refused.
pub(crate) enum Refused {
    Value(XmlValueError),
    CalendarFormat(String),
}

impl From<XmlValueError> for Refused {
    fn from(error: XmlValueError) -> Self {
        Self::Value(error)
    }
}

/// A property of an item, borrowed for reading or writing its text.
pub(crate) enum Slot<'a> {
    /// A string, and a color, which stays as the text read.
    Text(&'a mut String),
    Bool(&'a mut bool),
    Int(&'a mut i32),
    UInt(&'a mut u32),
    Double(&'a mut f64),
    /// Values of zero or less are ignored.
    FontSize(&'a mut i32),
    /// Kept between 2 and 20.
    GlowRadius(&'a mut i32),
    /// A format .NET refuses is ignored.
    ClockFormat(&'a mut String),
    /// A format .NET refuses fails.
    CalendarFormat(&'a mut String),
    SensorType(&'a mut SensorType),
    ValueType(&'a mut SensorValueType),
}

impl Slot<'_> {
    pub(crate) fn read(self, text: &str) -> Result<(), Refused> {
        match self {
            Self::Text(value) => text.clone_into(value),
            Self::Bool(value) => *value = xml::parse_bool(text)?,
            Self::Int(value) => *value = xml::parse_i32(text)?,
            Self::UInt(value) => *value = xml::parse_u32(text)?,
            Self::Double(value) => *value = xml::parse_f64(text)?,
            Self::FontSize(value) => {
                let read = xml::parse_i32(text)?;
                *value = if read > 0 { read } else { *value };
            }
            Self::GlowRadius(value) => *value = xml::parse_i32(text)?.clamp(2, 20),
            Self::ClockFormat(value) => {
                if is_valid_date_format(text) {
                    text.clone_into(value);
                }
            }
            Self::CalendarFormat(value) => {
                if !is_valid_date_format(text) {
                    return Err(Refused::CalendarFormat(text.to_owned()));
                }
                text.clone_into(value);
            }
            Self::SensorType(value) => *value = SensorType::from_xml(text),
            Self::ValueType(value) => *value = SensorValueType::from_xml(text),
        }
        Ok(())
    }

    pub(crate) fn write(&self) -> String {
        match self {
            Self::Text(value) | Self::ClockFormat(value) => (**value).clone(),
            // The program could not load the file at all.
            Self::CalendarFormat(value) if !is_valid_date_format(value) => {
                CALENDAR_DEFAULT.to_owned()
            }
            Self::CalendarFormat(value) => (**value).clone(),
            Self::Bool(value) => xml::write_bool(**value).to_owned(),
            Self::Int(value) | Self::FontSize(value) | Self::GlowRadius(value) => value.to_string(),
            Self::UInt(value) => value.to_string(),
            Self::Double(value) => xml::write_f64(**value),
            Self::SensorType(value) => value.as_xml().to_owned(),
            Self::ValueType(value) => value.as_xml().to_owned(),
        }
    }
}
