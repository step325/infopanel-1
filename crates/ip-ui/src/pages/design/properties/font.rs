//! The family and style of a text. The original changes a text when its panel is only
//! opened, to turn a missing font or the old `Bold` and `Italic` into what it has; here
//! that happens only when the user picks a family.

use eframe::egui::Ui;
use ip_model::TextStyle;

use crate::pages::Screen;
use crate::text::properties as text;
use crate::widgets::choice;

/// The style the old switches of a text ask for.
fn legacy(style: &TextStyle) -> &'static str {
    match (style.bold, style.italic) {
        (true, true) => "Bold Italic",
        (true, false) => "Bold",
        (false, true) => "Italic",
        (false, false) => "",
    }
}

/// Gives the text another family with the styles it has: the style stays if the family
/// has it, else that of the old switches, else the first
/// (`TextProperties.xaml.cs:93-215`).
fn take_family(style: &mut TextStyle, family: String, styles: &[String]) {
    style.font = family;
    if styles.is_empty() || styles.contains(&style.font_style) {
        return;
    }
    let asked = styles.iter().find(|name| *name == legacy(style));
    let chosen = asked.or_else(|| styles.first());
    style.font_style = chosen.cloned().unwrap_or_default();
}

/// The styles of an installed family; none for one that is not installed.
fn styles_of(screen: &mut Screen<'_>, family: &str) -> Vec<String> {
    if !screen.view.fonts.iter().any(|font| font == family) {
        return Vec::new();
    }
    let known = screen.view.design.styles.entry(family.to_owned());
    let backend = &mut screen.backend;
    known.or_insert_with(|| backend.font_styles(family)).clone()
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, style: &mut TextStyle) {
    let mut family = style.font.clone();
    let families = screen.view.fonts.iter().map(|f| (f.clone(), f.clone()));
    let shown = family.clone();
    choice(ui, text::FONT, &mut family, shown, families);
    if family != style.font {
        let styles = styles_of(screen, &family);
        take_family(style, family, &styles);
    }
    let styles = styles_of(screen, &style.font);
    let shown = style.font_style.clone();
    let options = styles.into_iter().map(|name| (name.clone(), name));
    choice(ui, text::FONT_STYLE, &mut style.font_style, shown, options);
}

#[cfg(test)]
mod tests {
    use ip_model::TextStyle;

    use super::take_family;

    fn taken(bold: bool, italic: bool, old: &str, styles: &[&str]) -> String {
        let mut style = TextStyle {
            bold,
            italic,
            font_style: old.to_owned(),
            ..TextStyle::default()
        };
        let styles: Vec<String> = styles.iter().map(|&s| s.to_owned()).collect();
        take_family(&mut style, "New".to_owned(), &styles);
        style.font_style
    }

    // Deduced from reading the C#, not observed.
    #[test]
    fn the_style_is_kept_else_taken_from_the_old_switches_else_the_first() {
        let all = ["Regular", "Bold", "Italic", "Bold Italic"];
        assert_eq!(taken(true, false, "Italic", &all), "Italic");
        assert_eq!(taken(true, true, "Black", &all), "Bold Italic");
        assert_eq!(taken(false, true, "", &all), "Italic");
        assert_eq!(taken(true, false, "", &["Light"]), "Light");
        assert_eq!(taken(false, false, "Black", &[]), "Black");
    }
}
