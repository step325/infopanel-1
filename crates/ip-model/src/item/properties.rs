//! Reading and writing the properties of a typed item, keeping the elements of the file
//! in their order.

use super::slot::{Refused, Slot};
use crate::ItemError;
use crate::xml::{XmlContent, XmlElement};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    /// A property of the type, by element name.
    Known(&'static str),
    /// An element the type does not have, or a repetition, which .NET ignores.
    Unknown(XmlElement),
}

/// The elements an item had in its file. The default is that of a new item, which is
/// written with every property in the order of .NET.
///
/// A property the file did not have is added only once it differs from its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout(Option<Vec<Entry>>);

/// A typed item: its element names and where each one is stored.
pub(crate) trait Properties: Default + Clone {
    /// Element names in the order .NET writes them, in groups.
    const NAMES: &'static [&'static [&'static str]];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>>;

    fn layout(&mut self) -> &mut Layout;
}

fn names<T: Properties>() -> impl Iterator<Item = &'static str> {
    T::NAMES.iter().flat_map(|group| group.iter().copied())
}

pub(crate) fn read<T: Properties>(element: &XmlElement) -> Result<T, ItemError> {
    let mut item = T::default();
    let mut entries = Vec::new();
    for child in element.children() {
        let name = names::<T>()
            .find(|name| *name == child.name())
            .filter(|name| !entries.contains(&Entry::Known(name)));
        let Some((name, slot)) = name.and_then(|name| Some((name, item.slot(name)?))) else {
            entries.push(Entry::Unknown(child.clone()));
            continue;
        };
        let text = child
            .text()
            .ok_or_else(|| ItemError::NotAValue(name.to_owned()))?;
        slot.read(text).map_err(|refused| match refused {
            Refused::Value(source) => ItemError::Value {
                element: name.to_owned(),
                source,
            },
            Refused::CalendarFormat(format) => ItemError::CalendarFormat(format),
        })?;
        entries.push(Entry::Known(name));
    }
    *item.layout() = Layout(Some(entries));
    Ok(item)
}

pub(crate) fn write<T: Properties>(item: &T) -> Vec<XmlElement> {
    let mut current = item.clone();
    let entries = match current.layout().0.take() {
        None => names::<T>().map(Entry::Known).collect(),
        Some(entries) => with_changes(&mut current, entries),
    };
    let element = |entry| match entry {
        Entry::Unknown(element) => Some(element),
        Entry::Known(name) => {
            let text = current.slot(name)?.write();
            let content = if text.is_empty() {
                XmlContent::Empty
            } else {
                XmlContent::Text(text)
            };
            Some(XmlElement::new(name, Vec::new(), content))
        }
    };
    entries.into_iter().filter_map(element).collect()
}

/// The other element .NET writes for the same property.
fn twin(name: &str) -> Option<&'static str> {
    match name {
        "_valueType" => Some("ValueType"),
        "ValueType" => Some("_valueType"),
        _ => None,
    }
}

/// Adds the properties the file did not have and that are no longer at their default,
/// each after the last element that .NET would write before it.
fn with_changes<T: Properties>(item: &mut T, mut entries: Vec<Entry>) -> Vec<Entry> {
    let mut defaults = T::default();
    let order: Vec<&str> = names::<T>().collect();
    let position = |name: &str| order.iter().position(|other| *other == name);
    for name in names::<T>() {
        let present = |other| entries.contains(&Entry::Known(other));
        if present(name) || twin(name).is_some_and(present) {
            continue;
        }
        let value = item.slot(name).map(|slot| slot.write());
        if value == defaults.slot(name).map(|slot| slot.write()) {
            continue;
        }
        let before = |entry: &Entry| matches!(entry, Entry::Known(other) if position(other) < position(name));
        let at = entries
            .iter()
            .rposition(before)
            .map_or(0, |found| found + 1);
        entries.insert(at, Entry::Known(name));
    }
    entries
}
