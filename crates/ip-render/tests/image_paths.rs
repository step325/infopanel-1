//! The path of an image comes from a profile somebody else may have written: a relative
//! one stays inside the assets, and none leads to another computer or to a device.
//!
//! The files the refused paths would reach are really there wherever the system of the
//! test can have them, so that a picture left out has not merely been missed.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::fs;
use std::path::PathBuf;

use image_common::{BLUE, Studio, file_image, pixel, solid, web_image};
use ip_model::{DisplayItem, ImageItem, Profile};

const NOT_PLAIN: &str = "the image name is not a plain file name";
const NOT_LOCAL: &str = "network and device paths are not opened; use a drive letter";

/// A folder of its own with `assets/<profile>` inside.
fn folder(name: &str) -> (PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let assets = root
        .join("assets")
        .join(Profile::default().guid.to_string());
    fs::create_dir_all(&assets).unwrap();
    (root, assets)
}

/// Draws `item` over several frames: what it shows and why loads failed.
fn shown(root: &std::path::Path, item: ImageItem) -> ([u8; 4], Vec<(String, String)>) {
    let mut studio = Studio::new();
    studio.renderer.set_assets_folder(root.join("assets"));
    let items = [DisplayItem::Image(item)];
    studio.loaded(&items);
    let drawn = studio.loaded(&items);
    let errors = studio.renderer.take_image_errors();
    let errors = errors.into_iter().map(|e| (e.source, e.reason)).collect();
    (pixel(&drawn, 2, 2), errors)
}

fn sized(mut item: ImageItem) -> ImageItem {
    (item.image.width, item.image.height) = (20, 10);
    item
}

fn absolute(path: &str) -> ImageItem {
    let mut item = sized(file_image(path));
    item.image.relative_path = false;
    item
}

fn assert_refused(root: &std::path::Path, item: ImageItem, path: &str, reason: &str) {
    let (color, errors) = shown(root, item);
    assert_ne!(color, BLUE, "{path} was drawn");
    assert_eq!(errors, [(path.to_owned(), reason.to_owned())], "{path}");
}

#[test]
fn a_relative_name_stays_inside_the_assets() {
    let (root, assets) = folder("relative");
    fs::write(root.join("outside.png"), solid(BLUE)).unwrap();
    fs::create_dir_all(assets.join("sub")).unwrap();
    let names = [
        "../../outside.png",
        "..\\..\\Windows\\win.ini",
        "sub/a.png",
        "C:\\x.png",
        "NUL",
    ];
    for name in names {
        // Where joining the name to the folder would look, on this system.
        fs::write(assets.join(name), solid(BLUE)).unwrap();
        assert_refused(&root, sized(file_image(name)), name, NOT_PLAIN);
    }
}

#[test]
fn a_network_or_device_path_is_not_opened() {
    let (root, _) = folder("remote");
    let file = root.join("a.png");
    fs::write(&file, solid(BLUE)).unwrap();
    fs::write(root.join("COM3"), solid(BLUE)).unwrap();
    // Two separators: elsewhere than on Windows, the same file.
    let doubled = format!("/{}", file.display());
    let device = root.join("COM3").display().to_string();
    let paths = [
        "\\\\server\\share\\a.png",
        "//server/share/a.png",
        "\\\\?\\C:\\a.png",
        "file://server/a.png",
        "COM3",
        &doubled,
        &device,
    ];
    for path in paths {
        assert_refused(&root, absolute(path), path, NOT_LOCAL);
    }
    // The last check is made where the file is opened, whatever names it.
    assert_refused(&root, web_image(&doubled), &doubled, NOT_LOCAL);
}

#[test]
fn a_plain_name_and_a_local_path_are_shown() {
    let (root, assets) = folder("allowed");
    fs::write(assets.join("a.png"), solid(BLUE)).unwrap();
    let plain = shown(&root, sized(file_image("a.png")));
    assert_eq!(plain, (BLUE, Vec::new()));
    let path = assets.join("a.png").display().to_string();
    assert_eq!(shown(&root, absolute(&path)), (BLUE, Vec::new()));
    // Nothing named is no error.
    let (_, errors) = shown(&root, sized(file_image("NO_IMAGE")));
    assert!(errors.is_empty(), "{errors:?}");
}
