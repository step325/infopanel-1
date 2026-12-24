//! Text as `SkiaGraphics` draws it: the system font the C# picks, then the layout of
//! `Topten.RichTextKit` 0.4.167 (Apache-2.0), of which this is a port of the part the
//! program uses: one style, both directions, wrapping, ellipsis and three alignments.

mod band;
mod bidi;
mod block;
mod breaking;
mod breaks;
mod classes;
mod draw;
mod ellipsis;
mod face;
mod fallback;
mod instance;
mod item;
mod library;
mod lines;
mod names;
mod paint;
mod pair_table;
mod reorder;
mod run;
mod select;
mod shape;
mod spaces;
mod table;

pub(crate) use item::request;
pub use library::{FaceInfo, FontLibrary, InstalledFont};
pub use names::extract_base_family_name;
pub use run::{GlyphRun, RunKind};

/// The font an element asks for, as the profile file says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontChoice<'a> {
    /// Family name.
    pub family: &'a str,
    /// Style name of the family; when it is not empty, `bold` and `italic` are ignored.
    pub style: &'a str,
    /// Bold, for the profiles without a style name.
    pub bold: bool,
    /// Italic, for the profiles without a style name.
    pub italic: bool,
}

/// The arguments of `DrawString` and `MeasureString` that decide the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRequest<'a> {
    /// The font.
    pub font: FontChoice<'a>,
    /// Size of the element, before the font scale of the profile.
    pub size: i32,
    /// Underlined.
    pub underline: bool,
    /// Struck through.
    pub strikeout: bool,
    /// One line only: the C# passes `Wrap` as `MaxLines = 1`, the reverse of its name.
    pub wrap: bool,
    /// Ends cut text with an ellipsis.
    pub ellipsis: bool,
    /// Width of the box, 0 for none.
    pub width: i32,
    /// Aligned to the right; without a width the text ends at its position.
    pub right_align: bool,
    /// Centred in the box, which wins over the right alignment; nothing without a width.
    pub center_align: bool,
}

/// One line of a laid out text.
#[derive(Debug, Clone)]
pub struct TextLine {
    /// Top of the line under the top of the text.
    pub y: f32,
    /// Height of the line.
    pub height: f32,
    /// Baseline under the top of the line.
    pub baseline: f32,
    /// Width without the trailing spaces.
    pub width: f32,
    /// The runs of glyphs, in the order of the text; `x` says where each one is.
    pub runs: Vec<GlyphRun>,
}

/// A text broken into lines and shaped.
#[derive(Debug, Clone, Default)]
pub struct TextLayout {
    /// The lines, top down.
    pub lines: Vec<TextLine>,
    /// The width of the widest line.
    pub measured_width: f32,
    /// The sum of the line heights.
    pub measured_height: f32,
    /// How far from the position of the element the text starts: negative for a text
    /// aligned to the right without a width.
    pub offset_x: f32,
}
