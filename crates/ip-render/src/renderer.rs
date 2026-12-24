//! The drawing of the elements of one profile into one frame.

use ip_frame::Frame;
use ip_model::{DisplayItem, Profile};
use skia_safe::{Canvas, Color};

use crate::chart::ChartMemory;
use crate::color::parse_color;
use crate::decorate::{Decorations, Marks};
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
        let (mut surface, marks, mut failures) =
            self.draw_items(profile, items, context, decorations)?;
        let above = self.painter(surface.canvas(), profile, context, decorations);
        failures.extend(above.decorated(profile, items, marks));
        self.end_frame(profile, context);
        let frame = surface.frame()?;
        self.surface = Some(surface);
        Ok(Rendered { frame, failures })
    }

    /// The frame everybody sees, with the guides alone over the items, and, when a window
    /// shows more, that of an overlay window: the `FPS` band and the marks of the editor.
    /// The profile is drawn once.
    pub fn render_for_windows(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
        decorations: &Decorations<'_>,
    ) -> Result<(Rendered, Option<Frame>), RenderError> {
        let (mut surface, marks, mut failures) =
            self.draw_items(profile, items, context, decorations)?;
        let frame = surface.frame()?;
        let selected = decorations.selection.is_some() && !marks.is_empty();
        let band = decorations.fps.is_some() && profile.show_fps;
        let mut of_window = None;
        if selected || band || decorations.hover_group.is_some() {
            let above = self.painter(surface.canvas(), profile, context, decorations);
            failures.extend(above.decorated(profile, items, marks));
            // A frame that cannot be read leaves the windows with that of everybody.
            of_window = surface.frame().ok();
        }
        self.end_frame(profile, context);
        self.surface = Some(surface);
        Ok((Rendered { frame, failures }, of_window))
    }

    /// A surface of the size of the frame with the items on it, the rectangles of the
    /// selected ones and what could not be drawn.
    fn draw_items(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
        decorations: &Decorations<'_>,
    ) -> Result<(Surface, Marks, Vec<ItemFailure>), RenderError> {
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
        self.images.receive(context.charts.now);
        self.shapes.start(items, context.charts.now);
        let mut painter = self.painter(canvas, profile, context, decorations);
        painter.items(items);
        let (marks, failures) = (painter.marks, painter.failures);
        Ok((surface, marks, failures))
    }

    /// What no consumer of the frame just drawn needs any more is let go.
    fn end_frame(&mut self, profile: &Profile, context: &FrameContext<'_>) {
        let now = context.charts.now;
        let counted = (!context.charts.preview).then_some(profile.guid);
        self.images.videos.end_frame(counted, now);
        self.charts.forget(now);
        self.images.sweep(now);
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
