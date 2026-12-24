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
//! `PanelDraw.cs` do, with these differences kept on purpose: animations are composed by
//! the rules of their format, a failed download keeps the previous picture, and no more
//! than 64 Mi pixels of a picture are held: a larger JPEG is decoded reduced, so it is
//! less sharp when drawn near its own size, and a larger picture of another format or
//! an animation is left out. Downloads and plugin images come through [`Network`] and
//! [`PluginImageSource`], which the program provides.
//!
//! A video file in an image element is played by `ip_video`, without sound: the renderer
//! owns one player for each file in use and stops it 10 seconds after its last frame
//! was asked for ([`Renderer::drop_unused`] does it when nothing is drawn). Differences
//! from the original: streams and videos of the web are not played yet; a video that
//! cannot be played, `ffmpeg` missing included, shows the placeholder, under the layer of
//! the element if it has one, where the C# shows the layer alone; no more than 8 play at once; a video larger than 1920 x 1080 pixels is
//! decoded at that size. The control bar of `ShowPanel` is that of `PanelDraw`, the
//! volume it shows included, though nothing is heard: that of the loudest element over all
//! the profiles, which here counts from the end of the frame that draws it, so a change
//! shows one frame late, and a profile no longer drawn counts for a second more.
//!
//! SVG files are neither read nor drawn here: the `infopanel-svg` helper (`ip_svg`, which
//! says where its pictures differ) does it in a process of its own, at the size each
//! element shows them, and the pixels are a picture like any other. So a turned SVG is a
//! turned picture, one frame or a few may show another size of it stretched, and no
//! more than four sizes of one file are held besides its natural one.
//!
//! Shapes, gradients, guides, grid and selection marks are those of `PanelDraw.cs`; an
//! element that fails is left out alone, where the C# loses the whole frame. Guides and
//! marks are drawn only when [`Decorations`] asks for them: to show a profile as the C#
//! program does on Windows, ask for the guides on every consumer.
//!
//! [`SharedFrames`] holds the one numbered frame of each profile for its consumers,
//! [`fit_to_panel`] gives a frame the size and rotation of a panel,
//! [`Renderer::save_png`] writes a still picture and [`SkiaJpegEncoder`] is the JPEG
//! encoder of the panels. The `FPS` band of the windows is drawn from the figures of
//! [`Decorations::fps`]. [`Renderer::measure`] gives the rectangle of every element
//! without drawing, for the hit test of the editor.
//!
//! The expected values of the tests come from `tools/oracle/render`, which runs the
//! original C# text functions, `tools/oracle/charts`, which runs those of the charts and
//! tables, `tools/oracle/images`, which runs those of the images, `tools/oracle/profile`,
//! which runs the whole `PanelDraw.Run`, `tools/oracle/video-bar`, which runs
//! `CreateVideoOverlay`, `tools/oracle/fit`, which runs `EnsureBitmapSize`, and
//! `tools/oracle/jpeg`.

mod chart;
mod color;
mod compare;
mod decode;
mod decorate;
mod error;
mod fit;
mod image;
mod jpeg;
mod paint;
mod pixels;
mod placement;
mod renderer;
mod scene;
mod shape;
mod shared;
mod still;
mod surface;
mod text;

pub use color::parse_color;
pub use compare::{Comparison, compare};
pub use decode::decode_picture;
pub use decorate::{Decorations, FpsReading, Grid, ItemBounds, Selection};
pub use error::RenderError;
pub use fit::fit_to_panel;
pub use image::{
    AskedPictures, ImageLoadError, Network, PluginFrame, PluginImageSource, USER_AGENT,
};
pub use jpeg::SkiaJpegEncoder;
pub use pixels::Pixels;
pub use placement::position;
pub use renderer::{Rendered, Renderer};
pub use scene::{ChartClock, FrameContext, ItemFailure};
pub use shared::{NumberedFrame, SharedFrames, Subscription};
pub use text::{
    FaceInfo, FontChoice, FontLibrary, GlyphRun, InstalledFont, RunKind, TextLayout, TextLine,
    TextRequest, extract_base_family_name,
};
