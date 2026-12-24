//! `DrawNormalText` and `DrawMarqueeText` of `PanelDraw`.

use ip_model::{ItemBase, TextStyle};

use super::draw::{DrawString, Glow};
use super::{FontChoice, TextRequest};
use crate::RenderError;
use crate::placement::{position, with_clip};
use crate::scene::Painter;

/// What the element asks of the font engine at this scale.
pub(crate) fn request(style: &TextStyle, scale: f32) -> TextRequest<'_> {
    TextRequest {
        font: FontChoice {
            family: &style.font,
            style: &style.font_style,
            bold: style.bold,
            italic: style.italic,
        },
        // `(int)Math.Floor(FontSize * scale)`
        size: position(style.font_size, scale),
        underline: style.underline,
        strikeout: style.strikeout,
        wrap: style.wrap,
        ellipsis: style.ellipsis,
        width: (style.width as f32 * scale) as i32,
        right_align: style.right_align,
        center_align: style.center_align,
    }
}

pub(super) fn glow(style: &TextStyle) -> Option<Glow<'_>> {
    style.glow_enabled.then_some(Glow {
        radius: style.glow_radius,
        color: &style.glow_color,
        blend: &style.glow_blend_mode,
    })
}

/// The pixels a scrolling text has moved, out of `total` before it repeats.
fn scrolled(utc_millis: i64, total: f32, speed: i32) -> i32 {
    let duration = f64::from(total) / f64::from(speed.max(1)) * 1000.0;
    let progress = (utc_millis as f64 % duration) / duration;
    (progress * f64::from(total)) as i32
}

impl Painter<'_, '_> {
    /// Draws an element of the text family.
    pub(crate) fn text(
        &mut self,
        base: &ItemBase,
        style: &TextStyle,
        text: &str,
        color: &str,
    ) -> Result<(), RenderError> {
        let scale = self.context.scale;
        let draw = DrawString {
            text,
            request: request(style, scale),
            color,
            x: position(base.x, scale),
            y: position(base.y, scale),
            height: (style.height as f32 * scale) as i32,
            rotation: base.rotation,
            glow: glow(style),
        };
        if style.marquee && style.width > 0 {
            return self.marquee(style, draw);
        }
        self.fonts.draw(self.canvas, &draw, self.font_scale)
    }

    /// Text wider than its box runs through it, twice, without alignment or rotation.
    fn marquee(&mut self, style: &TextStyle, draw: DrawString<'_>) -> Result<(), RenderError> {
        let scale = self.context.scale;
        let line = TextRequest {
            wrap: false,
            ellipsis: false,
            width: 0,
            right_align: false,
            center_align: false,
            ..draw.request
        };
        let (width, height) = self.fonts.measure(draw.text, &line, self.font_scale)?;
        let draw_width = draw.request.width;
        if width <= draw_width as f32 {
            return self.fonts.draw(self.canvas, &draw, self.font_scale);
        }
        let padding = (style.marquee_spacing as f32 * scale) as i32;
        let total = width + padding as f32;
        let offset = scrolled(self.context.utc_millis, total, style.marquee_speed);
        let clip_height = match style.height {
            height if height > 0 => (height as f32 * scale) as i32,
            _ => height as i32,
        };
        let first = DrawString {
            request: line,
            x: draw.x - offset,
            height: 0,
            rotation: 0,
            ..draw
        };
        let second = DrawString {
            x: first.x + width as i32 + padding,
            ..first
        };
        let (canvas, fonts, scale) = (self.canvas, &mut *self.fonts, self.font_scale);
        let mut result = Ok(());
        with_clip(canvas, draw.x, draw.y, (draw_width, clip_height), || {
            result = fonts
                .draw(canvas, &first, scale)
                .and_then(|()| fonts.draw(canvas, &second, scale));
        });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::scrolled;

    #[test]
    fn the_phase_follows_the_clock_and_a_null_speed_is_one_deduced() {
        assert_eq!(scrolled(0, 300.0, 50), 0);
        assert_eq!(scrolled(3000, 300.0, 50), 150);
        assert_eq!(scrolled(6000, 300.0, 50), 0);
        assert_eq!(scrolled(1000, 300.0, 0), 1);
    }
}
