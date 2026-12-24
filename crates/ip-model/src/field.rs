//! Properties of profiles and settings that read and write their whole element.

use ip_dotnet::XmlValueError;
use ip_dotnet::xml::{Guid, parse_f32, write_f32};

use crate::ItemError;
use crate::xml::{XmlContent, XmlElement};

/// A value that takes and gives its element.
pub(crate) trait Field {
    /// Takes the value of the element.
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError>;

    /// The element called `name`; `None` when there is to be none.
    fn write(&self, name: &str) -> Option<XmlElement>;
}

/// The value read from the text of an element.
fn parsed<T>(
    element: &XmlElement,
    parse: impl Fn(&str) -> Result<T, XmlValueError>,
) -> Result<T, ItemError> {
    let name = || element.name().to_owned();
    let text = element.text().ok_or_else(|| ItemError::NotAValue(name()))?;
    parse(text).map_err(|source| ItemError::Value {
        element: name(),
        source,
    })
}

fn leaf(name: &str, text: String) -> Option<XmlElement> {
    let content = XmlContent::Text(text);
    Some(XmlElement::new(name, Vec::new(), content))
}

impl Field for f32 {
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError> {
        *self = parsed(element, parse_f32)?;
        Ok(())
    }

    fn write(&self, name: &str) -> Option<XmlElement> {
        leaf(name, write_f32(*self))
    }
}

impl Field for Guid {
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError> {
        *self = parsed(element, str::parse)?;
        Ok(())
    }

    fn write(&self, name: &str) -> Option<XmlElement> {
        leaf(name, self.to_string())
    }
}

/// An element kept whole, such as a list of devices the model does not know yet; a new
/// one is written empty.
impl Field for Option<XmlElement> {
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError> {
        *self = Some(element.clone());
        Ok(())
    }

    fn write(&self, name: &str) -> Option<XmlElement> {
        let empty = || XmlElement::new(name, Vec::new(), XmlContent::Empty);
        Some(self.clone().unwrap_or_else(empty))
    }
}
