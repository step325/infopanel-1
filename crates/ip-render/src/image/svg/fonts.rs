//! The fonts of the system, for the text of an SVG: read once, at the first file that
//! has any.

use std::sync::{Arc, LazyLock};

use skia_safe::{FontMgr, FontStyle};
use usvg::Options;
use usvg::fontdb::Database;

/// The family Skia takes when none is named, which stands for a family not installed.
static FALLBACK: LazyLock<String> = LazyLock::new(|| {
    let face = FontMgr::new().legacy_make_typeface(None, FontStyle::normal());
    face.map_or_else(|| "Arial".to_owned(), |face| face.family_name())
});

static FONTS: LazyLock<Arc<Database>> = LazyLock::new(|| {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    fonts.set_serif_family(FALLBACK.as_str());
    fonts.set_sans_serif_family(FALLBACK.as_str());
    Arc::new(fonts)
});

pub(super) fn add(options: &mut Options<'_>) {
    options.font_family.clone_from(&FALLBACK);
    options.fontdb = FONTS.clone();
}
