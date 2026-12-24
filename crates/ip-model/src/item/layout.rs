//! What a typed item remembers of the element it came from.

use crate::xml::XmlElement;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Entry {
    /// A property of the type, by element name.
    Known(&'static str),
    /// An element the type does not have, or a repetition, which .NET ignores.
    Unknown(XmlElement),
}

/// The elements and attributes an item had in its file. The default is that of a new
/// item, which is written with every property in the order of .NET.
///
/// A property the file did not have is added only once it differs from its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout(pub(super) Option<Source>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Source {
    pub(super) entries: Vec<Entry>,
    /// Those of the element itself, but for those of XSI, which are written anew.
    pub(super) attributes: Vec<(String, String)>,
    /// Those of the properties that had some.
    pub(super) property_attributes: Vec<(&'static str, Vec<(String, String)>)>,
    /// The elements as read, when a property had its Linux name.
    pub(super) as_read: Option<Vec<XmlElement>>,
}

impl Layout {
    /// The attributes of the element of the item, for whoever writes it.
    pub(crate) fn attributes(&self) -> &[(String, String)] {
        self.0
            .as_ref()
            .map_or(&[], |source| source.attributes.as_slice())
    }

    /// Whether the file had the property `name` before the property `other`.
    pub(super) fn precedes(&self, name: &'static str, other: &'static str) -> bool {
        let entries = self.0.iter().flat_map(|source| &source.entries);
        let mut found = entries
            .skip_while(|entry| **entry != Entry::Known(name))
            .skip(1);
        found.any(|entry| *entry == Entry::Known(other))
    }
}
