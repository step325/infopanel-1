//! The drawing of the elements of one profile into one frame.

use ip_frame::Frame;
use ip_model::{DisplayItem, Profile};
use skia_safe::{Canvas, Color};

use crate::chart::ChartMemory;
use crate::color::parse_color;
use crate::decorate::Decorations;
use crate::image::ImageState;
use crate::scene::{FrameContext, ItemFailure, Painter};
use crate::shape::ShapeClocks;
use crate::surface::Surface;
use crate::{FontLibrary, RenderError};

/// A frame and what could not be put into it.
#[derive(Debug, Clone)]
pub struct Rendered {
    /// Premultiplied BGRA, of the size of the profile times the scale of the frame.
    pub frame: Frame,
    /// The elements left out, each with its reason. The others are all drawn.
    pub failures: Vec<ItemFailure>,
}

/// Owns the surface, the fonts, the images and what the charts remember. It is not `Send`: it lives on the drawing thread.
#[derive(Default)]
pub struct Renderer {
    fonts: FontLibrary,
    surface: Option<Surface>,
    charts: ChartMemory,
    shapes: ShapeClocks,
    pub(crate) images: ImageState,
}

impl Renderer {
    /// A renderer with the fonts of the system.
    pub fn new() -> Self {
        Self::default()
    }

    /// The fonts, also to measure text outside a frame.
    pub fn fonts(&mut self) -> &mut FontLibrary {
        &mut self.fonts
    }

    /// Draws the items in the order of the list: the last one is on top. Guides and the
    /// marks of the editor are left out.
    pub fn render(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
    ) -> Result<Rendered, RenderError> {
        self.render_decorated(profile, items, context, &Decorations::default())
    }

    /// Draws the items, and over them what `decorations` asks for.
    pub fn render_decorated(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
        decorations: &Decorations<'_>,
    ) -> Result<Rendered, RenderError> {
        // `(int)(Width * scale)`, as the previews of the C# make their bitmaps.
        let side = |side: i32| (side as f32 * context.scale) as i32;
        let size = (side(profile.width), side(profile.height));
        let mut surface = match self.surface.take() {
            Some(surface) if surface.size() == size => surface,
            _ => Surface::new(size.0, size.1)?,
        };
        let canvas = surface.canvas();
        // The C# leaves a new bitmap as it is when the color is not one.
        canvas.clear(Color::TRANSPARENT);
        if let Some(background) = parse_color(&profile.background_color) {
            canvas.clear(Color::new(background));
        }
        let now = context.charts.now;
        self.images.receive(now);
        self.shapes.start(items, now);
        let mut painter = self.painter(canvas, profile, context, decorations);
        painter.items(items);
        painter.decorate(profile, items);
        let counted = (!context.charts.preview).then_some(profile.guid);
        painter.images.videos.end_frame(counted, now);
        painter.charts.forget(now);
        painter.images.sweep(now);
        let failures = painter.failures;
        let frame = surface.frame()?;
        self.surface = Some(surface);
        Ok(Rendered { frame, failures })
    }

    /// The frame everybody sees, without the `FPS` band, and, when the band shows, that of
    /// an overlay window with it: the profile is drawn once.
    pub fn render_for_windows(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
        decorations: &Decorations<'_>,
    ) -> Result<(Rendered, Option<Frame>), RenderError> {
        let clean = Decorations {
            fps: None,
            ..*decorations
        };
        let rendered = self.render_decorated(profile, items, context, &clean)?;
        let Some(fps) = decorations.fps.filter(|_| profile.show_fps) else {
            return Ok((rendered, None));
        };
        let Some(mut surface) = self.surface.take() else {
            return Ok((rendered, None));
        };
        let mut painter = self.painter(surface.canvas(), profile, context, decorations);
        // A band that fails leaves the windows with the frame of everybody.
        let drawn = painter.fps_band(profile, fps);
        let banded = drawn.and_then(|()| surface.frame());
        self.surface = Some(surface);
        Ok((rendered, banded.ok()))
    }

    /// The state of one frame of `profile` on `canvas`.
    pub(crate) fn painter<'a, 'c>(
        &'a mut self,
        canvas: &'a Canvas,
        profile: &Profile,
        context: &'a FrameContext<'c>,
        decorations: &'a Decorations<'a>,
    ) -> Painter<'a, 'c> {
        Painter {
            canvas,
            fonts: &mut self.fonts,
            context,
            font_scale: profile.font_scale,
            charts: &mut self.charts,
            assets: self.images.folder(&profile.guid.to_string()),
            images: &mut self.images,
            failures: Vec::new(),
            shapes: &mut self.shapes,
            decorations,
            marks: Vec::new(),
        }
    }
}
