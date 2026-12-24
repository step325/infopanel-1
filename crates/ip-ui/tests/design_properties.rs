//! The panel of the text, which the whole family has.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, TextItem, TextStyle};

fn opened(dir: &TempDir, item: DisplayItem) -> Ui {
    let name = name_of(&item);
    let mut ui = design(dir, vec![item]);
    click_row(&mut ui, &name, Modifiers::NONE);
    ui
}

fn style(ui: &Ui) -> TextStyle {
    first_item(ui).style_mut().unwrap().clone()
}

#[test]
fn every_switch_of_a_text_changes_its_property() {
    type Flag = fn(&TextStyle) -> bool;
    let switches: [(&str, Flag); 9] = [
        ("Underline", |s| s.underline),
        ("Strikethrough", |s| s.strikeout),
        ("Right align", |s| s.right_align),
        ("Uppercase", |s| s.uppercase),
        ("Wrap Text", |s| !s.wrap),
        ("Ellipsis", |s| !s.ellipsis),
        ("Center align", |s| s.center_align),
        ("Marquee", |s| s.marquee),
        ("Glow effect", |s| s.glow_enabled),
    ];
    let dir = TempDir::new();
    let mut ui = opened(&dir, text_at("a", 0, 0));
    for (label, changed) in switches {
        click(&mut ui, label);
        assert!(changed(&style(&ui)), "{label}");
    }
}

#[test]
fn the_numbers_of_a_text_keep_to_the_limits() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, text_at("a", 0, 0));
    click(&mut ui, "Marquee");
    click(&mut ui, "Glow effect");
    click(&mut ui, "OK");
    for (label, typed) in [
        ("Fixed Width", "-5"),
        ("Marquee spacing", "-1"),
        ("Marquee speed", "5000"),
        ("Font Size", "0"),
        ("Glow radius", "99"),
        ("Rotation °", "200"),
    ] {
        write_number(&mut ui, label, typed);
    }
    let style = style(&ui);
    assert_eq!((style.width, style.marquee_spacing), (0, 0));
    // Not a limit: as `TextDisplayItem.FontSize`, zero or less is not taken.
    assert_eq!((style.marquee_speed, style.font_size), (1000, 20));
    assert_eq!(style.glow_radius, 20);
    assert_eq!(first_item(&ui).base().unwrap().rotation, 180);
    write_number(&mut ui, "Font Size", "33");
    write_number(&mut ui, "Font Size", "-5");
    assert_eq!(self::style(&ui).font_size, 33);
}

#[test]
fn the_text_is_the_name_and_colors_are_typed() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, text_at("a", 0, 0));
    write(&mut ui, "Text", "Hello");
    write(&mut ui, "Font Color", "#80ff0000");
    assert_eq!(name_of(&first_item(&ui)), "Hello");
    assert_eq!(style(&ui).color, "#80FF0000");
}

fn old_text(font: &str) -> DisplayItem {
    let mut item = TextItem::default();
    item.base.name = "old".into();
    item.style.font = font.into();
    item.style.bold = true;
    DisplayItem::Text(item)
}

#[test]
fn showing_a_text_with_a_missing_font_does_not_change_it() {
    let dir = TempDir::new();
    let ui = opened(&dir, old_text("Gone Bold"));
    assert_eq!(name_of(&first_item(&ui)), "old");
    assert_eq!(
        style(&ui),
        old_text("Gone Bold").style_mut().unwrap().clone()
    );
    assert!(shows(&ui, "Save"), "nothing to save");
}

#[test]
fn a_new_family_keeps_the_style_or_takes_the_old_flags() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, old_text("Gone"));
    choose(&mut ui, "Font Family", "Consolas");
    assert_eq!(style(&ui).font, "Consolas");
    assert_eq!(style(&ui).font_style, "Bold");
    choose(&mut ui, "Font Family", "Arial");
    assert_eq!(style(&ui).font_style, "Bold", "kept");
    choose(&mut ui, "Font Style", "Italic");
    assert_eq!(style(&ui).font_style, "Italic");
}

#[test]
fn the_glow_warning_can_be_silenced() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, text_at("a", 0, 0));
    click(&mut ui, "Glow effect");
    assert!(says(&ui, "may impact performance"));
    click(&mut ui, "Don't remind me again during this session");
    click(&mut ui, "OK");
    click(&mut ui, "Glow effect");
    click(&mut ui, "Glow effect");
    assert!(!says(&ui, "may impact performance"));
}
