//! What the editor shows over the items. None of it is part of the look of a profile,
//! and none of it is drawn unless the caller asks.

mod bounds;
mod marks;

use ip_model::ItemId;

pub(crate) use marks::Marks;

/// What one frame shows besides the items. The default shows nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Decorations<'a> {
    /// The guide lines. The C# program puts them on its windows, panels and web page.
    pub guides: bool,
    /// The selected items of the editor, when the profile is the selected one.
    pub selection: Option<Selection<'a>>,
    /// The group an item is dragged over.
    pub hover_group: Option<ItemId>,
}

/// The marks of the selected items.
#[derive(Debug, Clone, Copy)]
pub struct Selection<'a> {
    /// The selected items, wherever they are in the groups.
    pub items: &'a [ItemId],
    /// `SelectedItemColor`; no rectangle is drawn when it is not a color.
    pub color: &'a str,
    /// The grid, shown while some selected item is visible.
    pub grid: Option<Grid<'a>>,
}

/// The grid of the editor.
#[derive(Debug, Clone, Copy)]
pub struct Grid<'a> {
    /// Pixels between two lines (`GridLinesSpacing`); nothing when not above 0.
    pub spacing: f32,
    /// `GridLinesColor`.
    pub color: &'a str,
}
