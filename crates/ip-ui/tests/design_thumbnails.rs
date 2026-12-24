//! The pictures of the property panels (`MyImage` in `ImageProperties.xaml:307` and in
//! `CustomProperties.xaml:240,348`): the program renders them. Nearest:
//! `previews_of_every_format_are_shown` (`profiles.rs`), about the profile cards.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use ip_frame::{Frame, PixelFormat};
use ip_model::{DisplayItem, GaugeImage, GaugeItem, ImageItem, ImageType};
use ip_ui::{PictureSource, Thumbnail};

fn image_item(name: &str) -> ImageItem {
    let mut item = ImageItem::default();
    item.base.name = name.to_owned();
    item.image.file_path = Some(name.to_owned());
    item.image.relative_path = true;
    item
}

fn wanted(ui: &Ui) -> Vec<Thumbnail> {
    ui.state().state().wanted_thumbnails().to_vec()
}

fn asset(name: &str, size: [u32; 2]) -> Thumbnail {
    Thumbnail {
        profile: guid(1),
        source: PictureSource::Asset(name.to_owned()),
        size,
    }
}

#[test]
fn the_panel_of_a_picture_asks_for_it_and_shows_it() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, DisplayItem::Image(image_item("a.png")));
    assert_eq!(wanted(&ui), [asset("a.png", [200, 110])]);
    assert!(shows(&ui, "Image preview"));
    let frame = Frame::black(20, 11, PixelFormat::Rgba8888).unwrap();
    let state = ui.state_mut().state_mut();
    state.thumbnails.insert(asset("a.png", [200, 110]), frame);
    ui.run();
    menu(&mut ui, "Home");
    assert!(wanted(&ui).is_empty(), "nothing is on the screen");
}

#[test]
fn only_what_the_program_would_open_is_asked_for() {
    let dir = TempDir::new();
    let mut item = image_item("a.png");
    item.image.image_type = ImageType::Url;
    item.image.http_url = Some("http://host/b.png".to_owned());
    let mut ui = opened(&dir, DisplayItem::Image(item));
    let web = PictureSource::Address("http://host/b.png".to_owned());
    assert_eq!(wanted(&ui)[0].source, web);
    type_in(&mut ui, "HTTP/HTTPS URL", "x");
    ui.key_press(eframe::egui::Key::Backspace);
    ui.run();
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
    assert!(wanted(&ui).is_empty(), "no address");
    let other = TempDir::new();
    let mut item = image_item("a.png");
    item.image.file_path = Some(r"\\server\share\a.png".to_owned());
    item.image.relative_path = false;
    let ui = opened(&other, DisplayItem::Image(item));
    assert!(wanted(&ui).is_empty(), "refused");
}

#[test]
fn a_gauge_shows_each_image_and_runs_through_them() {
    let dir = TempDir::new();
    let mut gauge = GaugeItem::default();
    gauge.base.name = "g".to_owned();
    let names = ["a.png", "b.png", "c.png"];
    let images = names.map(|name| GaugeImage::Image(image_item(name)));
    gauge.images = images.into();
    let mut ui = opened(&dir, DisplayItem::Gauge(gauge));
    for name in names {
        assert!(wanted(&ui).contains(&asset(name, [35, 35])), "{name}");
        assert!(shows(&ui, &format!("Picture {name}")));
    }
    assert!(shows(&ui, "Gauge preview"));
    let mut shown = Vec::new();
    for _ in 0..24 {
        ui.step();
        let big = wanted(&ui).into_iter().find(|t| t.size == [150, 150]);
        shown.push(big.unwrap().source);
    }
    for name in names {
        let source = PictureSource::Asset(name.to_owned());
        assert!(shown.contains(&source), "{name}");
    }
}

fn textures(ui: &Ui) -> usize {
    ui.ctx.tex_manager().read().num_allocated()
}

/// A picture whose address changes, as the cover of a track, must not stay on the card.
#[test]
fn the_texture_of_a_picture_the_program_drops_is_freed() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, DisplayItem::Image(image_item("a.png")));
    let before = textures(&ui);
    let frame = Frame::black(20, 11, PixelFormat::Rgba8888).unwrap();
    let state = ui.state_mut().state_mut();
    state.thumbnails.insert(asset("a.png", [200, 110]), frame);
    ui.run();
    assert_eq!(textures(&ui), before + 1);
    ui.state_mut().state_mut().thumbnails.clear();
    ui.run();
    assert_eq!(textures(&ui), before);
}
