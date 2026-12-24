//! A property as a place to read into and write from, with the rule of its C# setter.

use ip_dotnet::{XmlValueError, is_valid_date_format, xml};

use super::color::is_color;
use super::gauge::{self, GaugeImage};
use super::{ImageType, SensorType, SensorValueType};
use crate::ItemError;
use crate::xml::{XmlContent, XmlElement};

const CALENDAR_DEFAULT: &str = "dd/MM/yyyy";

/// Why a value was refused.
enum Refused {
    Value(XmlValueError),
    CalendarFormat(String),
}

impl From<XmlValueError> for Refused {
    fn from(error: XmlValueError) -> Self {
        Self::Value(error)
    }
}

/// A property of an item, borrowed for reading or writing its element.
pub(crate) enum Slot<'a> {
    /// A string, and a color, which stays as the text read.
    Text(&'a mut String),
    /// A string that can be null, in which case there is no element.
    OptionalText(&'a mut Option<String>),
    /// An address, ignored unless it is empty or starts with one of the two schemes:
    /// the first in any case, the second exactly.
    Address(&'a mut Option<String>, [&'static str; 2]),
    /// A property whose setter does nothing: always written with this text.
    Fixed(&'static str),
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
    /// Negative values become zero.
    Seconds(&'a mut i32),
    /// A text SkiaSharp does not read as a color is ignored.
    LayerColor(&'a mut String),
    SensorType(&'a mut SensorType),
    ValueType(&'a mut SensorValueType),
    ImageType(&'a mut ImageType),
    /// The list of images of a gauge, which holds elements instead of a text.
    Images(&'a mut Vec<GaugeImage>),
}

fn is_address(text: &str, [any_case, exact]: [&str; 2]) -> bool {
    let start = text.get(..any_case.len());
    text.is_empty()
        || start.is_some_and(|start| start.eq_ignore_ascii_case(any_case))
        || text.starts_with(exact)
}

impl Slot<'_> {
    /// Takes the value of the element called `name`.
    pub(crate) fn read(self, name: &str, element: &XmlElement) -> Result<(), ItemError> {
        if let Self::Images(images) = self {
            *images = gauge::read_images(element);
            return Ok(());
        }
        let text = element.text();
        let text = text.ok_or_else(|| ItemError::NotAValue(name.to_owned()))?;
        self.read_text(text).map_err(|refused| match refused {
            Refused::Value(source) => ItemError::Value {
                element: name.to_owned(),
                source,
            },
            Refused::CalendarFormat(format) => ItemError::CalendarFormat(format),
        })
    }

    fn read_text(self, text: &str) -> Result<(), Refused> {
        match self {
            Self::Text(value) => text.clone_into(value),
            Self::OptionalText(value) => *value = Some(text.to_owned()),
            Self::Address(value, schemes) => {
                if is_address(text, schemes) {
                    *value = Some(text.to_owned());
                }
            }
            Self::Fixed(_) | Self::Images(_) => {}
            Self::Seconds(value) => *value = xml::parse_i32(text)?.max(0),
            Self::LayerColor(value) => {
                if is_color(text) {
                    text.clone_into(value);
                }
            }
            Self::ImageType(value) => *value = ImageType::from_xml(text),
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

    /// What the element of the property holds; `None` when there is to be none.
    pub(crate) fn write(&self) -> Option<XmlContent> {
        if let Self::Images(images) = self {
            return Some(gauge::write_images(images));
        }
        let text = self.text()?;
        Some(if text.is_empty() {
            XmlContent::Empty
        } else {
            XmlContent::Text(text)
        })
    }

    fn text(&self) -> Option<String> {
        Some(match self {
            Self::Text(value) | Self::ClockFormat(value) | Self::LayerColor(value) => {
                (**value).clone()
            }
            Self::OptionalText(value) | Self::Address(value, _) => return (**value).clone(),
            Self::Images(_) => return None,
            Self::Fixed(text) => (*text).to_owned(),
            // The program could not load the file at all.
            Self::CalendarFormat(value) if !is_valid_date_format(value) => {
                CALENDAR_DEFAULT.to_owned()
            }
            Self::CalendarFormat(value) => (**value).clone(),
            Self::Bool(value) => xml::write_bool(**value).to_owned(),
            Self::Int(value) | Self::FontSize(value) | Self::GlowRadius(value) => value.to_string(),
            Self::Seconds(value) => value.to_string(),
            Self::UInt(value) => value.to_string(),
            Self::Double(value) => xml::write_f64(**value),
            Self::SensorType(value) => value.as_xml().to_owned(),
            Self::ValueType(value) => value.as_xml().to_owned(),
            Self::ImageType(value) => value.as_xml().to_owned(),
        })
    }
}
