//! What one consumer shows over the items: the marks of the editor and the frame rate of
//! a window. None of it is part of the look of a profile, and none of it is drawn unless
//! the caller asks.

mod bounds;
mod marks;
mod measure;

use ip_model::{DisplayItem, ItemId, Profile};

use crate::scene::{ItemFailure, Painter};

pub(crate) use marks::Marks;
pub use measure::ItemBounds;

/// What one frame shows besides the items. The default shows nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Decorations<'a> {
    /// The guide lines. The C# program puts them on its windows, panels and web page.
    pub guides: bool,
    /// The selected items of the editor, when the profile is the selected one.
    pub selection: Option<Selection<'a>>,
    /// The group an item is dragged over.
    pub hover_group: Option<ItemId>,
    /// The figures of the `FPS` band, which is drawn when the profile has `ShowFps` and
    /// they are given: the C# gives them to its windows only.
    pub fps: Option<FpsReading>,
}

/// What a consumer measured of its own frames (`FpsCounter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FpsReading {
    /// Frames of the last second.
    pub frames_per_second: u32,
    /// Mean time a frame took, in milliseconds.
    pub frame_time_ms: u64,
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

impl Painter<'_, '_> {
    /// Draws over the items what the caller asked for, with the rectangles noted while
    /// they were drawn, and gives what of it could not be drawn.
    pub(crate) fn decorated(
        mut self,
        profile: &Profile,
        items: &[DisplayItem],
        marks: Marks,
    ) -> Vec<ItemFailure> {
        self.marks = marks;
        self.decorate(profile, items);
        self.failures
    }
}
