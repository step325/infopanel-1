//! One typeface with what the shaper and the layout need from it.

use skia_safe::{Font, Typeface};

use crate::RenderError;

/// The size RichTextKit shapes and reads the metrics at.
pub(super) const OVER_SCALE: i32 = 512;

/// A typeface ready to shape.
pub(super) struct Face {
    pub(super) typeface: Typeface,
    pub(super) shaping: harfrust::Font,
    /// Ascent (negative), descent and leading at [`OVER_SCALE`].
    pub(super) vertical: (f32, f32, f32),
    /// The advance at [`OVER_SCALE`] when `i` and `w` are equally wide.
    pub(super) fixed_width: Option<f32>,
}

fn fixed_width(typeface: &Typeface, font: &Font) -> Option<f32> {
    let glyphs = [
        typeface.unichar_to_glyph('i' as i32),
        typeface.unichar_to_glyph('w' as i32),
    ];
    let mut widths = [0.0; 2];
    font.get_widths(&glyphs, &mut widths);
    (widths[0] == widths[1]).then_some(widths[0])
}

impl Face {
    pub(super) fn new(typeface: Typeface) -> Result<Self, RenderError> {
        let error = || RenderError::Shaping(typeface.family_name());
        let (bytes, index) = typeface.to_font_bytes().ok_or_else(error)?;
        let shaping = harfrust::Font::new(bytes, index).ok_or_else(error)?;
        let font = Font::from_typeface(typeface.clone(), OVER_SCALE as f32);
        let metrics = font.metrics().1;
        Ok(Self {
            vertical: (metrics.ascent, metrics.descent, metrics.leading),
            fixed_width: fixed_width(&typeface, &font),
            typeface,
            shaping,
        })
    }

    pub(super) fn id(&self) -> u32 {
        self.typeface.unique_id()
    }
}
