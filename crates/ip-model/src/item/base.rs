use super::ItemId;
use super::slot::Slot;

/// What every display item has (`DisplayItem`).
///
/// Two are equal when their properties are, whatever their identities.
#[derive(Debug, Clone)]
pub struct ItemBase {
    /// Which item this is, while the program runs.
    pub id: ItemId,
    /// Label in the list, and the text of a text item.
    pub name: String,
    /// Not drawn.
    pub hidden: bool,
    /// Horizontal position, in pixels of the profile.
    pub x: i32,
    /// Vertical position.
    pub y: i32,
    /// Cannot be dragged.
    pub is_locked: bool,
    /// Degrees.
    pub rotation: i32,
}

impl PartialEq for ItemBase {
    fn eq(&self, other: &Self) -> bool {
        // Taken apart, so that a new property cannot be left out.
        let Self {
            id: _,
            name,
            hidden,
            x,
            y,
            is_locked,
            rotation,
        } = other;
        (&self.name, self.hidden, self.x, self.y) == (name, *hidden, *x, *y)
            && (self.is_locked, self.rotation) == (*is_locked, *rotation)
    }
}

impl Eq for ItemBase {}

impl Default for ItemBase {
    fn default() -> Self {
        Self {
            id: ItemId::default(),
            name: "DisplayItem".to_owned(),
            hidden: false,
            x: 100,
            y: 100,
            is_locked: false,
            rotation: 0,
        }
    }
}

impl ItemBase {
    pub(crate) const NAMES: &'static [&'static str] =
        &["Name", "Hidden", "X", "Y", "IsLocked", "Rotation"];

    pub(crate) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Name" => Slot::Text(&mut self.name),
            "Hidden" => Slot::Bool(&mut self.hidden),
            "X" => Slot::Int(&mut self.x),
            "Y" => Slot::Int(&mut self.y),
            "IsLocked" => Slot::Bool(&mut self.is_locked),
            "Rotation" => Slot::Int(&mut self.rotation),
            _ => return None,
        })
    }
}
