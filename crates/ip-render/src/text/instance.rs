//! The font the shaper reads, at the instance of a variable font that Skia draws.

use harfrust::font::Font;
use harfrust::{
    Buffer, FontFuncs, GlyphId, ShapeError, ShapeOptions, ShaperFont, shape as harfbuzz_shape,
};
use skia_safe::Typeface;

use super::face::OVER_SCALE;

/// The bits of a font index that pick the font in a collection; those above name an
/// instance of a variable font, counted from 1.
const COLLECTION_BITS: u32 = 16;

/// The advances of an instance as the HarfBuzz 7.3 of the C# program computes them: the
/// variation is rounded to whole font units before scaling, which harfrust does after.
struct WholeUnitAdvances<'a> {
    varied: &'a Font,
    plain: &'a Font,
}

impl FontFuncs for WholeUnitAdvances<'_> {
    fn glyph_h_advance(&self, font: &ShaperFont, glyph: GlyphId) -> i32 {
        let plain = self.plain.glyph_metrics().h_advance(glyph);
        let delta = self.varied.glyph_metrics().h_advance(glyph) - plain;
        font.scale().scale_x((plain + delta.round()) as i32)
    }
}

/// A typeface file ready to shape.
pub(super) struct ShapingFont {
    font: Font,
    /// The default instance, when `font` is another one.
    plain: Option<Font>,
}

impl ShapingFont {
    /// Reads the file of the typeface, at the instance its index names, as `hb_font_create`
    /// does: fontconfig names one, so on Linux the oracle shapes with it.
    pub(super) fn new(typeface: &Typeface) -> Option<Self> {
        let (bytes, index) = typeface.to_font_bytes()?;
        let font = Font::new(bytes, index & ((1 << COLLECTION_BITS) - 1))?;
        let Some(instance) = (index >> COLLECTION_BITS).checked_sub(1) else {
            return Some(Self { font, plain: None });
        };
        Some(Self {
            font: font.instance_builder().named_instance(instance).build(),
            plain: Some(font),
        })
    }

    /// Shapes the buffer at [`OVER_SCALE`].
    pub(super) fn shape(&self, buffer: &mut Buffer) -> Result<(), ShapeError> {
        let advances = self.plain.as_ref().map(|plain| WholeUnitAdvances {
            varied: &self.font,
            plain,
        });
        let funcs = advances.as_ref().map(|funcs| funcs as &dyn FontFuncs);
        let font = ShaperFont::new(&self.font)
            .with_scale(OVER_SCALE)
            .with_font_funcs(funcs);
        harfbuzz_shape(&font, buffer, ShapeOptions::new())
    }
}
