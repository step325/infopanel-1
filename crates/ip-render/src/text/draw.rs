//! `SkiaGraphics.DrawString`: rotation and glow around the text.

use skia_safe::canvas::SaveLayerRec;
use skia_safe::{BlendMode, Canvas, Color, Paint, image_filters};

use super::paint::paint;
use super::{FontLibrary, TextRequest};
use crate::RenderError;
use crate::color::color;
use crate::placement::{center, rotate};

/// The glow of an element which has one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Glow<'a> {
    pub(super) radius: i32,
    /// Empty for the color of the text at 60%.
    pub(super) color: &'a str,
    pub(super) blend: &'a str,
}

/// The arguments of one `DrawString`.
#[derive(Debug, Clone, Copy)]
pub(super) struct DrawString<'a> {
    pub(super) text: &'a str,
    pub(super) request: TextRequest<'a>,
    pub(super) color: &'a str,
    pub(super) x: i32,
    pub(super) y: i32,
    /// Only the centre of rotation depends on it.
    pub(super) height: i32,
    pub(super) rotation: i32,
    pub(super) glow: Option<Glow<'a>>,
}

/// `SKBlendMode` by name, whatever the case. A name the enum lacks is `Clear` for the
/// C#, which makes the text vanish: here it is drawn normally.
fn blend_mode(name: &str) -> BlendMode {
    use BlendMode::*;
    const MODES: [BlendMode; 29] = [
        Clear, Src, Dst, SrcOver, DstOver, SrcIn, DstIn, SrcOut, DstOut, SrcATop, DstATop, Xor,
        Plus, Modulate, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight,
        SoftLight, Difference, Exclusion, Multiply, Hue, Saturation, Color, Luminosity,
    ];
    let named = |mode: &&BlendMode| format!("{mode:?}").eq_ignore_ascii_case(name);
    MODES.iter().find(named).copied().unwrap_or(SrcOver)
}

fn glow_color(glow: &Glow<'_>, text: Color) -> Result<Color, RenderError> {
    if glow.color.is_empty() {
        // `(byte)(255 * 0.6f)`
        return Ok(Color::from_argb(153, text.r(), text.g(), text.b()));
    }
    color(glow.color)
}

impl FontLibrary {
    /// The centre of rotation: of the box, the missing sides taken from the text.
    fn pivot(&mut self, draw: &DrawString<'_>, scale: f32) -> Result<(i32, i32), RenderError> {
        let (width, height) = (draw.request.width, draw.height);
        if width > 0 && height > 0 {
            return Ok(center(draw.x, draw.y, width, height));
        }
        let measured = self.measure(draw.text, &draw.request, scale)?;
        // The C# halves a measured side as a `float`, then truncates.
        let half = |side: i32, measured: f32| match side {
            side if side > 0 => side / 2,
            _ => (measured / 2.0) as i32,
        };
        Ok((
            draw.x + half(width, measured.0),
            draw.y + half(height, measured.1),
        ))
    }

    /// Draws one text on the canvas.
    pub(super) fn draw(
        &mut self,
        canvas: &Canvas,
        draw: &DrawString<'_>,
        scale: f32,
    ) -> Result<(), RenderError> {
        if draw.text.is_empty() {
            return Ok(());
        }
        let text_color = color(draw.color)?;
        let glow = draw.glow.filter(|glow| glow.radius > 0);
        let glow = match glow {
            Some(glow) => Some((glow, glow_color(&glow, text_color)?)),
            None => None,
        };
        let pivot = match draw.rotation {
            0 => (0, 0),
            _ => self.pivot(draw, scale)?,
        };
        let layout = self.layout(draw.text, &draw.request, scale)?;
        let origin = (draw.x as f32 + layout.offset_x, draw.y as f32);
        let text = |color| paint(canvas, &layout, &draw.request, color, origin);
        canvas.save();
        rotate(canvas, draw.rotation, pivot);
        match glow {
            None => text(text_color),
            Some((glow, color)) => {
                // Outer layer: glow and text together, blended on the background.
                let mut outer = Paint::default();
                outer.set_blend_mode(blend_mode(glow.blend));
                canvas.save_layer(&SaveLayerRec::default().paint(&outer));
                let sigma = glow.radius as f32;
                let mut blurred = Paint::default();
                let filter = image_filters::blur((sigma, sigma), None, None, None);
                blurred.set_image_filter(filter);
                canvas.save_layer(&SaveLayerRec::default().paint(&blurred));
                text(color);
                canvas.restore();
                text(text_color);
                canvas.restore();
            }
        }
        canvas.restore();
        Ok(())
    }
}
