//! What the editor marks on the overlay window of the profile being edited, as the
//! interface thread tells it to the drawing one: the selected elements, the grid and the
//! group a drag would enter (`PanelDraw.cs:50-117`). Previews, canvas, panels and web
//! page never get it, where the C# draws it for all but the previews.

use ip_model::{Guid, ItemId};
use ip_render::{Decorations, Grid, Selection};

/// The marks of one profile.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Marks {
    pub(crate) profile: Guid,
    pub(crate) selected: Vec<ItemId>,
    /// `SelectedItemColor`.
    pub(crate) color: String,
    /// `GridLinesSpacing` and `GridLinesColor`, when the grid is asked for.
    pub(crate) grid: Option<(f32, String)>,
    pub(crate) hovered: Option<ItemId>,
}

impl Marks {
    /// `base` with the marks over it.
    pub(crate) fn over<'a>(&'a self, base: Decorations<'a>) -> Decorations<'a> {
        let grid = self.grid.as_ref().map(|(spacing, color)| Grid {
            spacing: *spacing,
            color,
        });
        Decorations {
            selection: Some(Selection {
                items: &self.selected,
                color: &self.color,
                grid,
            }),
            hover_group: self.hovered,
            ..base
        }
    }
}
