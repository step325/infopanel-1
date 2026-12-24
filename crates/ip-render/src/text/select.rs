//! `SkiaGraphics.CreateTypeface`: which system font an element gets.

use skia_safe::font_style::{Slant, Weight, Width};
use skia_safe::{FontMgr, FontStyle, Typeface};

use super::FontChoice;
use super::names::{extract_base_family_name, is_requested, width_from_name};

/// Families never picked for a name that only shares a word with them.
const SYMBOL_FONTS: [&str; 4] = ["Webdings", "Wingdings", "Symbol", "Marlett"];

/// `None` only when the system has no font at all.
pub(super) fn create_typeface(mgr: &FontMgr, choice: &FontChoice<'_>) -> Option<Typeface> {
    let found = if choice.style.is_empty() {
        load(mgr, choice)
    } else {
        styled(mgr, choice.family, choice.style)
    };
    found.or_else(|| mgr.legacy_make_typeface(None, FontStyle::normal()))
}

/// The style of the family with exactly this name.
fn styled(mgr: &FontMgr, family: &str, style: &str) -> Option<Typeface> {
    let mut set = mgr.match_family(family);
    for index in 0..set.count() {
        let (font_style, name) = set.style(index);
        if name.as_deref() == Some(style) {
            return mgr.legacy_make_typeface(Some(family), font_style);
        }
    }
    None
}

/// `LoadTypeface`: the old profiles, which only say bold and italic.
fn load(mgr: &FontMgr, choice: &FontChoice<'_>) -> Option<Typeface> {
    let weight = if choice.bold {
        Weight::BOLD
    } else {
        Weight::NORMAL
    };
    let slant = if choice.italic {
        Slant::Italic
    } else {
        Slant::Upright
    };
    let width: Width = width_from_name(choice.family);
    let style = FontStyle::new(weight, width, slant);
    let requested = |name: &str| {
        let found = mgr.legacy_make_typeface(Some(name), style)?;
        is_requested(name, &found.family_name()).then_some(found)
    };
    let base = extract_base_family_name(choice.family);
    requested(choice.family)
        .or_else(|| requested(&base).filter(|_| base != choice.family))
        .or_else(|| similar(mgr, choice.family, style))
        .or_else(|| mgr.legacy_make_typeface(Some("Arial"), style))
}

/// `FindSimilarFont`: the first family that holds any word of the name.
fn similar(mgr: &FontMgr, asked: &str, style: FontStyle) -> Option<Typeface> {
    let words: Vec<String> = asked
        .split(' ')
        .filter(|word| !word.is_empty())
        .map(str::to_uppercase)
        .collect();
    let symbol = |family: &str| {
        SYMBOL_FONTS
            .iter()
            .any(|name| family.contains(&name.to_uppercase()))
    };
    mgr.family_names()
        .filter(|family| {
            let upper = family.to_uppercase();
            !symbol(&upper) && words.iter().any(|word| upper.contains(word.as_str()))
        })
        .filter_map(|family| mgr.legacy_make_typeface(Some(family.as_str()), style))
        .find(|face| !face.family_name().eq_ignore_ascii_case("Segoe UI"))
}
