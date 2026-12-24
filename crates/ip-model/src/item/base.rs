use super::slot::Slot;

/// What every display item has (`DisplayItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemBase {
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

impl Default for ItemBase {
    fn default() -> Self {
        Self {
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
