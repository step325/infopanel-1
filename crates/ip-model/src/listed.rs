//! The lists of profiles and of hotkeys, where an element that cannot be read is kept
//! without losing the others.

use crate::ItemError;
use crate::OpaqueItem;
use crate::field::Field;
use crate::item::properties::{self, Properties};
use crate::xml::{XmlContent, XmlElement};

/// One element of a list.
#[derive(Debug, Clone, PartialEq)]
pub enum Listed<T> {
    /// One that was understood.
    Known(T),
    /// Anything else, written back as read.
    Opaque(OpaqueItem),
}

impl<T> Listed<T> {
    /// The value, if it was understood.
    pub fn known(&self) -> Option<&T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Opaque(_) => None,
        }
    }
}

/// A type that is listed, under its element name.
pub(crate) trait Tagged: Properties {
    /// Name of the element.
    const TAG: &'static str;
}

fn from_element<T: Tagged>(element: &XmlElement) -> Listed<T> {
    let opaque = |problem: Option<ItemError>| {
        Listed::Opaque(OpaqueItem {
            element: element.clone(),
            problem,
        })
    };
    if element.name() != T::TAG || !element.attributes().is_empty() {
        return opaque(None);
    }
    properties::read(element).map_or_else(|problem| opaque(Some(problem)), Listed::Known)
}

fn to_element<T: Tagged>(listed: &Listed<T>) -> XmlElement {
    match listed {
        Listed::Known(value) => {
            let children = XmlContent::Elements(properties::write(value));
            XmlElement::new(T::TAG, Vec::new(), children)
        }
        Listed::Opaque(opaque) => opaque.element.clone(),
    }
}

/// The children of an element holding a list.
pub(crate) fn read_list<T: Tagged>(element: &XmlElement) -> Vec<Listed<T>> {
    element.children().iter().map(from_element).collect()
}

/// The content of an element holding a list.
pub(crate) fn write_list<T: Tagged>(list: &[Listed<T>]) -> XmlContent {
    if list.is_empty() {
        return XmlContent::Empty;
    }
    XmlContent::Elements(list.iter().map(to_element).collect())
}

impl<T: Tagged> Field for Vec<Listed<T>> {
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError> {
        *self = read_list(element);
        Ok(())
    }

    fn write(&self, name: &str) -> Option<XmlElement> {
        Some(XmlElement::new(name, Vec::new(), write_list(self)))
    }
}
