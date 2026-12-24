//! An element kept as it is.

use super::TYPE;
use crate::ItemError;
use crate::xml::XmlElement;

/// An element the model has no type for, or could not understand: written back as read.
#[derive(Debug, Clone, PartialEq)]
pub struct OpaqueItem {
    pub(crate) element: XmlElement,
    pub(crate) problem: Option<ItemError>,
}

impl OpaqueItem {
    /// The .NET class name the element declares.
    pub fn type_name(&self) -> Option<&str> {
        self.element.attribute(TYPE)
    }

    /// Why an item of a type the model knows could not be read.
    pub fn problem(&self) -> Option<&ItemError> {
        self.problem.as_ref()
    }

    /// The element as read.
    pub fn element(&self) -> &XmlElement {
        &self.element
    }
}
