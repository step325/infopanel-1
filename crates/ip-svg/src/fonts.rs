//! The fonts of the system, for the text of an SVG: read at the first text of a file.

use std::sync::{Arc, LazyLock};

use usvg::Options;
use usvg::fontdb::{Database, Family};

use crate::helper::FAMILY;

/// The fonts, and the family taken when none is named, which also stands for a family
/// not installed: that of Skia in the program, told by the client.
static FONTS: LazyLock<(Arc<Database>, String)> = LazyLock::new(|| {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    let told = std::env::var(FAMILY).ok();
    let fallback = told.unwrap_or_else(|| fonts.family_name(&Family::SansSerif).to_owned());
    fonts.set_serif_family(fallback.as_str());
    fonts.set_sans_serif_family(fallback.as_str());
    (Arc::new(fonts), fallback)
});

pub(crate) fn add(options: &mut Options<'_>) {
    let (fonts, fallback) = &*FONTS;
    options.font_family.clone_from(fallback);
    options.fontdb = fonts.clone();
}
