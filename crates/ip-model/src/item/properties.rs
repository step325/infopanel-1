//! Reading and writing the properties of a typed item, keeping the elements of the file
//! in their order.

use super::other_name::{restore, windows_name};
use super::slot::Slot;
use crate::ItemError;
use crate::xml::XmlElement;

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
pub struct Layout(Option<Source>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Source {
    entries: Vec<Entry>,
    /// The elements as read, when a property had its Linux name.
    as_read: Option<Vec<XmlElement>>,
}

/// A typed item: its element names and where each one is stored.
pub(crate) trait Properties: Default + Clone {
    /// Element names in the order .NET writes them, in groups.
    const NAMES: &'static [&'static [&'static str]];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>>;

    fn layout(&mut self) -> &mut Layout;

    /// Called once every element of the file has been read.
    fn finish_read(&mut self) {}
}

fn names<T: Properties>() -> impl Iterator<Item = &'static str> {
    T::NAMES.iter().flat_map(|group| group.iter().copied())
}

pub(crate) fn read<T: Properties>(element: &XmlElement) -> Result<T, ItemError> {
    let mut item = T::default();
    let mut entries = Vec::new();
    let mut renamed = false;
    for child in element.children() {
        let other = windows_name(child, element);
        let wanted = other.unwrap_or(child.name());
        let name = names::<T>()
            .find(|name| *name == wanted)
            .filter(|name| !entries.contains(&Entry::Known(name)));
        let Some((name, slot)) = name.and_then(|name| Some((name, item.slot(name)?))) else {
            entries.push(Entry::Unknown(child.clone()));
            continue;
        };
        slot.read(child.name(), child)?;
        renamed |= other.is_some();
        entries.push(Entry::Known(name));
    }
    let as_read = renamed.then(|| element.children().to_vec());
    *item.layout() = Layout(Some(Source { entries, as_read }));
    item.finish_read();
    Ok(item)
}

pub(crate) fn write<T: Properties>(item: &T) -> Vec<XmlElement> {
    let mut current = item.clone();
    let (entries, as_read) = match current.layout().0.take() {
        None => (names::<T>().map(Entry::Known).collect(), None),
        Some(source) => (with_changes(&mut current, source.entries), source.as_read),
    };
    let element = |entry| match entry {
        Entry::Unknown(element) => Some(element),
        Entry::Known(name) => current.slot(name)?.write(name),
    };
    let written = entries.into_iter().filter_map(element).collect();
    match as_read {
        Some(as_read) => restore(written, &as_read),
        None => written,
    }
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
        let value = item.slot(name).and_then(|slot| slot.write(name));
        if value == defaults.slot(name).and_then(|slot| slot.write(name)) {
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
