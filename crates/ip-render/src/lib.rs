//! Drawing of a profile with Skia, which lives in this crate only: the others receive an
//! [`ip_frame::Frame`].
//!
//! A [`Renderer`] owns the Skia surface and fonts and is not `Send`: the drawing thread
//! creates it and only bytes leave it. The text is laid out with the rules of
//! `Topten.RichTextKit` 0.4.167, which the C# program uses (see [`FontLibrary::layout`]).
//!
//! Not done: bidirectional text. A word written right to left alone is drawn in its
//! order; mixed directions, and the breaking and cutting of such text, are not those of
//! the original.
//!
//! Graphs, bars, donuts and tables are drawn as `GraphDraw.cs` and `PanelDraw.cs` do, the
//! odd parts included: the newest sample is at the left of a graph, and a scale that does
//! not start at 0 flattens the line or lets it out of its box, because the C# cuts the
//! height at the maximum instead of at the span.
//!
//! The expected values of the tests come from `tools/oracle/render`, which runs the
//! original C# text functions, and from `tools/oracle/charts`, which runs those of the
//! charts and tables.

mod chart;
mod color;
mod compare;
mod error;
mod pixels;
mod placement;
mod renderer;
mod scene;
mod surface;
mod text;

pub use color::parse_color;
pub use compare::{Comparison, compare};
pub use error::RenderError;
pub use pixels::Pixels;
pub use placement::position;
pub use renderer::{Rendered, Renderer};
pub use scene::{ChartClock, FrameContext, ItemFailure};
pub use text::{
    FaceInfo, FontChoice, FontLibrary, GlyphRun, InstalledFont, RunKind, TextLayout, TextLine,
    TextRequest, extract_base_family_name,
};
