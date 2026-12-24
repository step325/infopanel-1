//! SVG files, drawn as vectors at every frame (`CanvasExtensions.DrawPicture`). What is
//! drawn is the plain document of `ip_svg`, which reads the file in a process of its own
//! and says what differs from the `Svg.Skia` of the C#.

use ip_svg::Plain;
use skia_safe::{Canvas, FontMgr, Point, Size, svg};

/// A parsed SVG and its natural size.
pub(crate) struct Drawing {
    dom: svg::Dom,
    size: (i32, i32),
}

impl Drawing {
    pub(crate) fn new(plain: &Plain) -> Result<Self, String> {
        let dom = svg::Dom::from_bytes(plain.document.as_bytes(), FontMgr::new());
        let mut dom = dom.map_err(|error| error.to_string())?;
        dom.set_container_size(Size::new(plain.canvas.0, plain.canvas.1));
        Ok(Self {
            dom,
            size: plain.size,
        })
    }

    /// The size an element without one of its own takes: that of the `CullRect`.
    pub(crate) fn size(&self) -> (i32, i32) {
        self.size
    }

    /// Stretches the document into the box and turns it. The centre of the turn takes
    /// half the *width* for the height too, as the C# does: a picture that is not square
    /// moves when turned. Opacity is ignored there, so it is not asked here.
    pub(crate) fn draw(&self, canvas: &Canvas, x: i32, y: i32, size: (i32, i32), degrees: i32) {
        if self.size.0 <= 0 || self.size.1 <= 0 {
            return;
        }
        let (x, y) = (x as f32, y as f32);
        let (width, height) = (size.0 as f32, size.1 as f32);
        let half = width / 2.0;
        let centre = Point::new((x + half).trunc(), (y + half).trunc());
        canvas.save();
        canvas.translate(centre);
        canvas.rotate(degrees as f32, None);
        canvas.translate(-centre);
        canvas.translate((x, y));
        canvas.scale((width / self.size.0 as f32, height / self.size.1 as f32));
        self.dom.render(canvas);
        canvas.restore();
    }
}

#[cfg(test)]
mod tests;
