//! What the element of a property is when written.

use ip_dotnet::{is_valid_date_format, xml};

use super::gauge;
use super::group;
use super::slot::Slot;
use crate::xml::{XmlContent, XmlElement};

const CALENDAR_DEFAULT: &str = "dd/MM/yyyy";

impl Slot<'_> {
    /// The element of the property; `None` when there is to be none.
    pub(crate) fn write(&self, name: &str) -> Option<XmlElement> {
        let mut attributes = Vec::new();
        let content = match self {
            Self::Field(field) => return field.write(name),
            Self::Images(images) => gauge::write_images(images),
            Self::Items(items) => group::write_items(items),
            Self::Nullable(None) => {
                attributes.push(("xsi:nil".to_owned(), "true".to_owned()));
                XmlContent::Empty
            }
            _ => {
                let text = self.text()?;
                if text.is_empty() {
                    XmlContent::Empty
                } else {
                    XmlContent::Text(text)
                }
            }
        };
        Some(XmlElement::new(name, attributes, content))
    }

    fn text(&self) -> Option<String> {
        Some(match self {
            Self::Text(value) | Self::ClockFormat(value) | Self::CheckedColor(value) => {
                (**value).clone()
            }
            Self::OptionalText(value) | Self::Address(value, _) => return (**value).clone(),
            Self::Images(_) | Self::Items(_) | Self::Field(_) => return None,
            Self::Nullable(value) => return (**value).map(xml::write_f64),
            Self::Radius(radius, sides) => return radius.written(*sides).map(|r| r.to_string()),
            Self::Fixed(text) => (*text).to_owned(),
            // The program could not load the file at all.
            Self::CalendarFormat(value) if !is_valid_date_format(value) => {
                CALENDAR_DEFAULT.to_owned()
            }
            Self::CalendarFormat(value) => (**value).clone(),
            Self::Bool(value) => xml::write_bool(**value).to_owned(),
            Self::Int(value) | Self::Positive(value) | Self::Side(value, _) => value.to_string(),
            Self::GlowRadius(value) | Self::Span(value) | Self::Seconds(value) => value.to_string(),
            Self::Clamped(value, ..) => value.to_string(),
            Self::Count(read, items) => return read.written(*items).map(|c| c.to_string()),
            Self::UInt(value) => value.to_string(),
            Self::Double(value) => xml::write_f64(**value),
            Self::Enum(value) => value.written().to_owned(),
        })
    }
}
