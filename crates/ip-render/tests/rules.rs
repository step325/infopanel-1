//! The rules every element follows: place, visibility, groups, order and failures.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::context;
use ip_eval::Locale;
use ip_frame::{AlphaType, PixelFormat};
use ip_model::{DisplayItem, GroupItem, Profile, TextItem, read_display_items};
use ip_render::{RenderError, Rendered, Renderer, position};
use ip_sensors::Snapshot;

fn text(x: i32, color: &str) -> TextItem {
    let mut item = TextItem::default();
    item.base.name = "Mg".to_owned();
    item.base.x = x;
    item.base.y = 4;
    item.style.font = "Liberation Sans".to_owned();
    item.style.color = color.to_owned();
    item
}

fn draw(items: Vec<DisplayItem>, background: &str) -> Rendered {
    let profile = Profile {
        width: 80,
        height: 40,
        background_color: background.to_owned(),
        ..Profile::default()
    };
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let frame_context = context(&snapshot, &locale);
    Renderer::new()
        .render(&profile, &items, &frame_context)
        .unwrap()
}

fn pixels(items: Vec<DisplayItem>) -> Vec<u8> {
    draw(items, "#FF000000").frame.data().to_vec()
}

#[test]
fn a_position_is_floored_after_scaling_as_in_csharp_deduced() {
    assert_eq!(position(-7, 0.5), -4);
    assert_eq!(position(7, 0.5), 3);
    assert_eq!(position(100, 1.0), 100);
}

#[test]
fn the_frame_is_premultiplied_bgra_of_the_size_of_the_profile() {
    let frame = draw(Vec::new(), "#80FF0000").frame;
    assert_eq!((frame.width(), frame.height()), (80, 40));
    assert_eq!(frame.format(), PixelFormat::Bgra8888);
    assert_eq!(frame.alpha(), AlphaType::Premultiplied);
    assert_eq!(&frame.data()[..4], &[0, 0, 128, 128]);
}

/// The previews of the C# are bitmaps of the profile times their scale, truncated.
#[test]
fn a_preview_has_the_size_of_the_profile_times_its_scale() {
    let profile = Profile {
        width: 201,
        height: 100,
        background_color: "#FFFF0000".to_owned(),
        ..Profile::default()
    };
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let mut frame_context = context(&snapshot, &locale);
    frame_context.scale = 0.25;
    let drawn = Renderer::new().render(&profile, &[], &frame_context);
    let frame = drawn.unwrap().frame;
    assert_eq!((frame.width(), frame.height()), (50, 25));
    frame_context.scale = 0.001;
    let drawn = Renderer::new().render(&profile, &[], &frame_context);
    assert!(matches!(drawn, Err(RenderError::Surface { .. })));
}

#[test]
fn a_background_that_is_no_color_leaves_the_frame_transparent() {
    let frame = draw(Vec::new(), "nothing").frame;
    assert!(frame.data().iter().all(|&byte| byte == 0));
}

#[test]
fn hidden_items_and_hidden_groups_are_not_drawn() {
    let mut hidden = text(2, "#FFFFFFFF");
    hidden.base.hidden = true;
    let group = GroupItem {
        base: hidden.base.clone(),
        items: vec![DisplayItem::Text(text(2, "#FFFFFFFF"))],
        ..GroupItem::default()
    };
    let drawn = pixels(vec![DisplayItem::Text(hidden), DisplayItem::Group(group)]);
    assert_eq!(drawn, pixels(Vec::new()));
}

#[test]
fn a_group_draws_its_items_where_they_are_and_ignores_its_own_place() {
    let child = DisplayItem::Text(text(2, "#FFFFFFFF"));
    let mut group = GroupItem {
        items: vec![child.clone()],
        ..GroupItem::default()
    };
    group.base.x = 30;
    group.base.rotation = 90;
    assert_eq!(pixels(vec![DisplayItem::Group(group)]), pixels(vec![child]));
}

#[test]
fn the_last_item_is_on_top() {
    let red = DisplayItem::Text(text(2, "#FFFF0000"));
    let green = DisplayItem::Text(text(2, "#FF00FF00"));
    let over = pixels(vec![red.clone(), green.clone()]);
    assert_ne!(over, pixels(vec![green, red]));
    let (bgra, _) = over.as_chunks::<4>();
    assert!(bgra.iter().any(|pixel| pixel[1] > 200 && pixel[2] < 50));
}

#[test]
fn an_item_that_fails_is_reported_and_the_others_are_drawn() {
    let good = DisplayItem::Text(text(2, "#FFFFFFFF"));
    let mut bad = text(2, "#zz");
    bad.base.name = "broken".to_owned();
    bad.style.glow_enabled = true;
    let rendered = draw(vec![DisplayItem::Text(bad), good.clone()], "#FF000000");
    assert_eq!(rendered.frame.data(), pixels(vec![good]));
    let [failure] = rendered.failures.as_slice() else {
        panic!("{:?}", rendered.failures);
    };
    assert_eq!(failure.name, "broken");
    assert!(matches!(failure.error, RenderError::Color(_)));
}

#[test]
fn an_item_that_cannot_be_read_is_reported_not_skipped_in_silence() {
    let xml = br#"<?xml version="1.0"?>
<ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <DisplayItem xsi:type="HologramDisplayItem"><Name>new</Name></DisplayItem>
</ArrayOfDisplayItem>"#;
    let items = read_display_items(xml).unwrap().items;
    let rendered = draw(items, "#FF000000");
    let [failure] = rendered.failures.as_slice() else {
        panic!("{:?}", rendered.failures);
    };
    assert_eq!(failure.error, RenderError::NotDrawnYet("unknown"));
}

#[test]
fn an_unknown_blend_mode_draws_the_glow_normally_deduced() {
    let glowing = |mode: &str| {
        let mut item = text(8, "#FFFFFFFF");
        item.style.glow_enabled = true;
        item.style.glow_color = "#FFFF0000".to_owned();
        item.style.glow_blend_mode = mode.to_owned();
        pixels(vec![DisplayItem::Text(item)])
    };
    assert_eq!(glowing("Bogus"), glowing("SrcOver"));
    assert_eq!(glowing("screen"), glowing("Screen"));
}
