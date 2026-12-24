//! The part of XML that `XmlSerializer` uses, as a small tree: it keeps everything
//! needed to write a document back the way .NET wrote it.

mod emit;
mod parse;

pub(crate) use emit::emit;
pub(crate) use parse::parse;

/// The namespace of `xsi:type` and `xsi:nil`.
pub(crate) const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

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
    /// Which attributes are in the XML Schema instance namespace (`type`, `nil`).
    xsi: Vec<usize>,
}

impl XmlElement {
    pub(crate) fn new(
        name: impl Into<String>,
        attributes: Vec<(String, String)>,
        content: XmlContent,
    ) -> Self {
        let mut element = Self {
            name: name.into(),
            attributes,
            content,
            xsi: Vec::new(),
        };
        element.resolve_xsi(&["xsi"]);
        element
    }

    /// Notes which attributes are in the XSI namespace: those with one of the prefixes
    /// bound to it where the element stands.
    pub(crate) fn resolve_xsi(&mut self, prefixes: &[impl AsRef<str>]) {
        let is_xsi = |(name, _): &(String, String)| {
            let prefix = name.split_once(':').map(|(prefix, _)| prefix);
            prefix.is_some_and(|prefix| prefixes.iter().any(|p| p.as_ref() == prefix))
        };
        let attributes = self.attributes.iter().enumerate();
        self.xsi = attributes
            .filter_map(|(index, a)| is_xsi(a).then_some(index))
            .collect();
    }

    /// The value of the XSI attribute called `local`, under whatever prefix.
    pub(crate) fn xsi_attribute(&self, local: &str) -> Option<&str> {
        let attributes = self.xsi.iter().filter_map(|&i| self.attributes.get(i));
        let mut named = attributes.filter(|(name, _)| {
            let found = name.split_once(':').map(|(_, found)| found);
            found == Some(local)
        });
        named.next().map(|(_, value)| value.as_str())
    }

    /// The attributes to write again as read: all but those of XSI, which follow from
    /// what the element holds.
    pub(crate) fn kept_attributes(&self) -> Vec<(String, String)> {
        let attributes = self.attributes.iter().enumerate();
        let kept = attributes.filter(|(index, _)| !self.xsi.contains(index));
        kept.map(|(_, attribute)| attribute.clone()).collect()
    }

    /// The element with these attributes after its own, which win over them.
    pub(crate) fn with_attributes(mut self, more: &[(String, String)]) -> Self {
        for (name, value) in more {
            if self.attribute(name).is_none() {
                self.attributes.push((name.clone(), value.clone()));
            }
        }
        self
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
