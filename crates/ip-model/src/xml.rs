//! The part of XML that `XmlSerializer` uses, as a small tree: it keeps everything
//! needed to write a document back the way .NET wrote it.

mod emit;
mod parse;

pub(crate) use emit::emit;
pub(crate) use parse::parse;

/// What an element holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlContent {
    /// Written `<Name />`.
    Empty,
    /// Text between the two tags, with references resolved and `\n` line ends.
    Text(String),
    /// Child elements. Text and comments between them are not kept.
    Elements(Vec<XmlElement>),
}

/// An element with its attributes, in the order of the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlElement {
    name: String,
    attributes: Vec<(String, String)>,
    content: XmlContent,
}

impl XmlElement {
    pub(crate) fn new(
        name: impl Into<String>,
        attributes: Vec<(String, String)>,
        content: XmlContent,
    ) -> Self {
        Self {
            name: name.into(),
            attributes,
            content,
        }
    }

    /// The tag name, prefix included.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Names and values of the attributes, namespace declarations included.
    pub fn attributes(&self) -> &[(String, String)] {
        &self.attributes
    }

    /// The value of an attribute, by its full name.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        let found = self.attributes.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    }

    /// What the element holds.
    pub fn content(&self) -> &XmlContent {
        &self.content
    }

    /// The child elements, none for an empty element or a text.
    pub fn children(&self) -> &[XmlElement] {
        match &self.content {
            XmlContent::Elements(children) => children,
            _ => &[],
        }
    }

    /// The text of an element holding a value; `None` when it has child elements.
    pub(crate) fn text(&self) -> Option<&str> {
        match &self.content {
            XmlContent::Empty => Some(""),
            XmlContent::Text(text) => Some(text),
            XmlContent::Elements(_) => None,
        }
    }
}
