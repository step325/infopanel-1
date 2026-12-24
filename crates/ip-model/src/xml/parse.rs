use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion, escape};

use super::{XmlContent, XmlElement};
use crate::ModelError;

/// Real files nest a handful of levels; the limit protects the recursive writer.
const MAX_DEPTH: usize = 64;

/// An element whose end tag has not been read yet.
struct Open {
    element: XmlElement,
    text: String,
    children: Vec<XmlElement>,
}

impl Open {
    fn close(self) -> XmlElement {
        let mut element = self.element;
        element.content = if self.children.is_empty() {
            XmlContent::Text(self.text)
        } else {
            XmlContent::Elements(self.children)
        };
        element
    }
}

#[derive(Default)]
struct Tree {
    open: Vec<Open>,
    root: Option<XmlElement>,
}

impl Tree {
    fn start(&mut self, tag: &BytesStart) -> Result<(), ModelError> {
        if self.open.len() >= MAX_DEPTH {
            return Err(ModelError::TooDeep);
        }
        self.open.push(Open {
            element: element(tag)?,
            text: String::new(),
            children: Vec::new(),
        });
        Ok(())
    }

    fn attach(&mut self, element: XmlElement) -> Result<(), ModelError> {
        if let Some(parent) = self.open.last_mut() {
            parent.children.push(element);
        } else if self.root.replace(element).is_some() {
            return Err(ModelError::Unbalanced);
        }
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<(), ModelError> {
        match self.open.last_mut() {
            Some(open) => open.text.push_str(text),
            None if text.trim().is_empty() => {}
            None => return Err(ModelError::Unbalanced),
        }
        Ok(())
    }

    fn event(&mut self, event: Event) -> Result<(), ModelError> {
        match event {
            Event::Start(tag) => self.start(&tag),
            Event::Empty(tag) => self.attach(element(&tag)?),
            Event::End(_) => {
                let open = self.open.pop().ok_or(ModelError::Unbalanced)?;
                self.attach(open.close())
            }
            Event::Text(text) => self.text(&text),
            Event::CData(data) => self.text(&data),
            Event::GeneralRef(reference) => self.text(&resolve(&reference)?),
            Event::DocType(_) => Err(ModelError::DocumentType),
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) | Event::Eof => Ok(()),
        }
    }
}

/// Parses a document whose line ends are already `\n`, and returns its root.
pub(crate) fn parse(text: &str) -> Result<XmlElement, ModelError> {
    let mut reader = Reader::from_str(text);
    let mut tree = Tree::default();
    loop {
        match reader.read_event().map_err(syntax)? {
            Event::Eof => break,
            event => tree.event(event)?,
        }
    }
    match tree.root {
        Some(root) if tree.open.is_empty() => Ok(root),
        _ => Err(ModelError::Unbalanced),
    }
}

fn syntax(error: impl std::fmt::Display) -> ModelError {
    ModelError::Syntax(error.to_string())
}

fn element(tag: &BytesStart) -> Result<XmlElement, ModelError> {
    let mut attributes = Vec::new();
    for attribute in tag.attributes() {
        let attribute = attribute.map_err(syntax)?;
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(syntax)?;
        attributes.push((attribute.key.as_ref().to_owned(), value.into_owned()));
    }
    let name = tag.name().as_ref().to_owned();
    Ok(XmlElement::new(name, attributes, XmlContent::Empty))
}

fn resolve(reference: &BytesRef) -> Result<String, ModelError> {
    if let Some(character) = reference.resolve_char_ref().map_err(syntax)? {
        return Ok(character.to_string());
    }
    let name: &str = reference;
    escape::resolve_predefined_entity(name)
        .map(str::to_owned)
        .ok_or_else(|| ModelError::UnknownEntity(name.to_owned()))
}
