//! SVG files, drawn as vectors at every frame (`CanvasExtensions.DrawPicture`). The C#
//! reads them with `Svg.Skia`, here the SVG module of Skia does.
//!
//! Known gap: that module does not read `<style>` sheets, which `Svg.Skia` does, so a
//! shape colored by a class comes out black (observed on both with a red rectangle).
//! Colors in attributes and in `style="..."` are read.

use skia_safe::{Canvas, FontMgr, Point, Size, svg};

/// A parsed SVG and the size of its document.
pub(crate) struct Drawing {
    dom: svg::Dom,
    size: Size,
}

impl Drawing {
    pub(crate) fn load(bytes: &[u8]) -> Result<Self, String> {
        let dom = svg::Dom::from_bytes(bytes, FontMgr::new());
        let mut dom = dom.map_err(|error| error.to_string())?;
        let root = dom.root();
        let mut size = root.intrinsic_size();
        // Without a width of its own, or with a relative one, that of the view box.
        let view = root.view_box();
        if size.width <= 0.0 {
            size.width = view.map_or(0.0, |view| view.width());
        }
        if size.height <= 0.0 {
            size.height = view.map_or(0.0, |view| view.height());
        }
        dom.set_container_size(size);
        Ok(Self { dom, size })
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        (self.size.width as i32, self.size.height as i32)
    }

    /// Stretches the document into the box and turns it. The centre of the turn takes
    /// half the *width* for the height too, as the C# does: a picture that is not square
    /// moves when turned. Opacity is ignored there, so it is not asked here.
    pub(crate) fn draw(&self, canvas: &Canvas, x: i32, y: i32, size: (i32, i32), degrees: i32) {
        if self.size.width <= 0.0 || self.size.height <= 0.0 {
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
        canvas.scale((width / self.size.width, height / self.size.height));
        self.dom.render(canvas);
        canvas.restore();
    }
}
