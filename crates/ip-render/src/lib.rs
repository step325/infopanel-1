//! Drawing of a profile with Skia, which lives in this crate only: the others receive an
//! [`ip_frame::Frame`].
//!
//! A [`Renderer`] owns the Skia surface and fonts and is not `Send`: the drawing thread
//! creates it and only bytes leave it. The text is laid out with the rules of
//! `Topten.RichTextKit` 0.4.167, which the C# program uses (see [`FontLibrary::layout`]).
//!
//! Text of both directions is placed as `RichTextKit` places it, odd parts included: a
//! text whose first strong character is right to left is aligned to the right unless the
//! element centres it. Known to differ, in text mixing directions with invisible
//! characters (joiners, soft hyphen, embedding controls): where the spaces and signs
//! next to them go. Marks placed without the help of the font may sit a fraction of a
//! pixel higher or lower.
//!
//! A variable font is shaped at the instance its index names, as HarfBuzz does with what
//! the C# passes it. fontconfig names one (observed). DirectWrite is expected not to
//! (deduced): on Windows the glyphs would be those of the style, at the advances of the
//! default instance, as in the original.
//!
//! Graphs, bars, donuts and tables are drawn as `GraphDraw.cs` and `PanelDraw.cs` do, the
//! odd parts included: the newest sample is at the left of a graph, and a scale that does
//! not start at 0 flattens the line or lets it out of its box, because the C# cuts the
//! height at the maximum instead of at the span.
//!
//! Images, animations, SVG, gauges and plugin images are drawn as `LockedImage.cs` and
//! `PanelDraw.cs` do, with two differences kept on purpose: animations are composed by
//! the rules of their format, and a failed download keeps the previous picture. Videos
//! are not drawn yet. Downloads and plugin images come through [`Network`] and
//! [`PluginImageSource`], which the program provides.
//!
//! The expected values of the tests come from `tools/oracle/render`, which runs the
//! original C# text functions, and from `tools/oracle/charts`, which runs those of the
//! charts and tables, and from `tools/oracle/images`, which runs those of the images.

mod chart;
mod color;
mod compare;
mod error;
mod image;
mod pixels;
mod placement;
mod renderer;
mod scene;
mod surface;
mod text;

pub use color::parse_color;
pub use compare::{Comparison, compare};
pub use error::RenderError;
pub use image::{ImageLoadError, Network, PluginFrame, PluginImageSource, USER_AGENT};
pub use pixels::Pixels;
pub use placement::position;
pub use renderer::{Rendered, Renderer};
pub use scene::{ChartClock, FrameContext, ItemFailure};
pub use text::{
    FaceInfo, FontChoice, FontLibrary, GlyphRun, InstalledFont, RunKind, TextLayout, TextLine,
    TextRequest, extract_base_family_name,
};
