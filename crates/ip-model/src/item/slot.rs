//! A property as a place to read into and write from, with the rule of its C# setter.

use ip_dotnet::{XmlValueError, is_valid_date_format, xml};

use super::DisplayItem;
use super::color::is_color;
use super::donut::ReadRadius;
use super::enums::XmlName;
use super::gauge::{self, GaugeImage};
use super::group::{self, ReadCount};
use crate::ItemError;
use crate::field::Field;
use crate::xml::XmlElement;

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
    /// A `double?`, written with `xsi:nil` when empty.
    Nullable(&'a mut Option<f64>),
    /// Values of zero or less are ignored.
    Positive(&'a mut i32),
    /// Kept between 2 and 20.
    GlowRadius(&'a mut i32),
    /// Only 1 to 360 is taken.
    Span(&'a mut i32),
    /// A format .NET refuses is ignored.
    ClockFormat(&'a mut String),
    /// A format .NET refuses fails.
    CalendarFormat(&'a mut String),
    /// Negative values become zero.
    Seconds(&'a mut i32),
    /// Kept between a least and a most.
    Clamped(&'a mut i32, i32, i32),
    /// A text SkiaSharp does not read as a color is ignored.
    CheckedColor(&'a mut String),
    Enum(&'a mut dyn XmlName),
    /// A side of a donut: positive, and noted as set after the radius.
    Side(&'a mut i32, &'a mut bool),
    /// The radius of a donut, with its two sides.
    Radius(&'a mut ReadRadius, [i32; 2]),
    /// The list of images of a gauge, which holds elements instead of a text.
    Images(&'a mut Vec<GaugeImage>),
    /// The items of a group.
    Items(&'a mut Vec<DisplayItem>),
    /// The number of items of a group, with what the file said.
    Count(&'a mut ReadCount, usize),
    /// A property that reads and writes its whole element.
    Field(&'a mut dyn Field),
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
        let refused = |refused| match refused {
            Refused::Value(source) => ItemError::Value {
                element: name.to_owned(),
                source,
            },
            Refused::CalendarFormat(format) => ItemError::CalendarFormat(format),
        };
        match self {
            Self::Images(images) => *images = gauge::read_images(element),
            Self::Items(items) => *items = group::read_items(element),
            Self::Count(count, _) => count.read(element.text()),
            Self::Field(field) => field.read(element)?,
            Self::Nullable(value) if is_nil(element).map_err(refused)? => *value = None,
            slot => {
                let text = element.text();
                let text = text.ok_or_else(|| ItemError::NotAValue(name.to_owned()))?;
                slot.read_text(text).map_err(refused)?;
            }
        }
        Ok(())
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
            Self::Fixed(_) | Self::Images(_) | Self::Items(_) | Self::Count(..) => {}
            // Read whole, before the text is looked at.
            Self::Field(_) => {}
            Self::Positive(_)
            | Self::Side(..)
            | Self::Radius(..)
            | Self::Span(_)
            | Self::GlowRadius(_)
            | Self::Seconds(_)
            | Self::Clamped(..) => self.read_bounded(xml::parse_i32(text)?),
            Self::CheckedColor(value) => {
                if is_color(text) {
                    text.clone_into(value);
                }
            }
            Self::Enum(value) => value.read(text),
            Self::Bool(value) => *value = xml::parse_bool(text)?,
            Self::Int(value) => *value = xml::parse_i32(text)?,
            Self::UInt(value) => *value = xml::parse_u32(text)?,
            Self::Double(value) => *value = xml::parse_f64(text)?,
            Self::Nullable(value) => *value = Some(xml::parse_f64(text)?),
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
        }
        Ok(())
    }
}

impl Slot<'_> {
    /// The integers whose setter does not take every value.
    fn read_bounded(self, read: i32) {
        match self {
            Self::Positive(value) if read > 0 => *value = read,
            Self::Side(value, after_radius) if read > 0 => (*value, *after_radius) = (read, true),
            Self::Radius(radius, _) => radius.read(read),
            Self::Span(value) if (1..=360).contains(&read) => *value = read,
            Self::GlowRadius(value) => *value = read.clamp(2, 20),
            Self::Seconds(value) => *value = read.max(0),
            Self::Clamped(value, least, most) => *value = read.clamp(least, most),
            _ => {}
        }
    }
}

/// Whether the element says it holds no value, as .NET reads `xsi:nil`.
fn is_nil(element: &XmlElement) -> Result<bool, Refused> {
    let nil = element.xsi_attribute("nil").map(xml::parse_bool);
    Ok(nil.transpose()?.unwrap_or(false))
}
