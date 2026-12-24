//! The fonts of the system, each looked up once.

use std::collections::HashMap;
use std::rc::Rc;

use skia_safe::font_style::{Slant, Weight, Width};
use skia_safe::{FontMgr, FontStyle, Typeface};

use super::face::Face;
use super::select::create_typeface;
use super::{FontChoice, TextRequest};
use crate::RenderError;

/// A font of the system, as Skia describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceInfo {
    /// Family name.
    pub family: String,
    /// 400 is regular, 700 bold.
    pub weight: i32,
    /// 5 is normal.
    pub width: i32,
    /// 0 upright, 1 italic, 2 oblique.
    pub slant: i32,
}

/// What tells one build of an installed font from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstalledFont {
    /// Number of glyphs.
    pub glyph_count: usize,
    /// Units of the em square.
    pub units_per_em: i32,
    /// Bytes of the font file.
    pub file_length: usize,
}

impl FaceInfo {
    fn of(typeface: &Typeface) -> Self {
        let style = typeface.font_style();
        Self {
            family: typeface.family_name(),
            weight: *style.weight(),
            width: *style.width(),
            slant: style.slant() as i32,
        }
    }
}

type Choice = (String, String, bool, bool);

/// Fonts and what was already looked up. It belongs to the drawing thread.
pub struct FontLibrary {
    pub(crate) mgr: FontMgr,
    chosen: HashMap<Choice, Typeface>,
    faces: HashMap<u32, Rc<Face>>,
    /// The font for a character missing in a face.
    pub(super) matched: HashMap<(u32, u32), Option<Typeface>>,
}

impl Default for FontLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl FontLibrary {
    /// The fonts installed on the system.
    pub fn new() -> Self {
        Self {
            mgr: FontMgr::new(),
            chosen: HashMap::new(),
            faces: HashMap::new(),
            matched: HashMap::new(),
        }
    }

    /// The family names, sorted, for the lists of the editor (`FontCache`).
    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> = self.mgr.family_names().collect();
        names.sort_by_key(|name| (name.to_lowercase(), name.clone()));
        names.dedup();
        names
    }

    /// The style names of a family, in the order of the system.
    pub fn styles(&self, family: &str) -> Vec<String> {
        let mut set = self.mgr.match_family(family);
        let count = set.count();
        (0..count)
            .map(|index| set.style(index).1.unwrap_or_default())
            .collect()
    }

    /// The font an element gets.
    pub fn face_info(&mut self, choice: &FontChoice<'_>) -> Result<FaceInfo, RenderError> {
        Ok(FaceInfo::of(&self.typeface(choice)?))
    }

    /// The installed font of a family with a style, or `None` if the system would give
    /// another family.
    pub fn installed(
        &self,
        family: &str,
        weight: i32,
        width: i32,
        slant: i32,
    ) -> Option<InstalledFont> {
        let slant = match slant {
            0 => Slant::Upright,
            1 => Slant::Italic,
            _ => Slant::Oblique,
        };
        let style = FontStyle::new(Weight::from(weight), Width::from(width), slant);
        let found = self.mgr.legacy_make_typeface(Some(family), style)?;
        let file_length = found.to_font_bytes()?.0.len();
        (found.family_name() == family).then(|| InstalledFont {
            glyph_count: found.count_glyphs(),
            units_per_em: found.units_per_em().unwrap_or_default(),
            file_length,
        })
    }

    /// `MeasureString`: the width of the box, or of the text, and the height.
    pub fn measure(
        &mut self,
        text: &str,
        request: &TextRequest<'_>,
        font_scale: f32,
    ) -> Result<(f32, f32), RenderError> {
        let layout = self.layout(text, request, font_scale)?;
        let width = match request.width {
            0 => layout.measured_width,
            width => width as f32,
        };
        Ok((width, layout.measured_height))
    }

    /// The C# typeface cache of `CreateTypeface`.
    pub(super) fn typeface(&mut self, choice: &FontChoice<'_>) -> Result<Typeface, RenderError> {
        let key = (
            choice.family.to_owned(),
            choice.style.to_owned(),
            choice.bold,
            choice.italic,
        );
        if let Some(found) = self.chosen.get(&key) {
            return Ok(found.clone());
        }
        let found = create_typeface(&self.mgr, choice)
            .ok_or_else(|| RenderError::NoFont(choice.family.to_owned()))?;
        self.chosen.insert(key, found.clone());
        Ok(found)
    }

    pub(super) fn face(&mut self, typeface: &Typeface) -> Result<Rc<Face>, RenderError> {
        if let Some(face) = self.faces.get(&typeface.unique_id()) {
            return Ok(face.clone());
        }
        let face = Rc::new(Face::new(typeface.clone())?);
        self.faces.insert(face.id(), face.clone());
        Ok(face)
    }
}
