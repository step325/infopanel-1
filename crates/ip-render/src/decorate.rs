//! What one consumer shows over the items: the marks of the editor and the frame rate of
//! a window. None of it is part of the look of a profile, and none of it is drawn unless
//! the caller asks.

mod bounds;
mod marks;
mod measure;

use ip_model::ItemId;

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
