//! The images of all the hosts, kept up to date by what the manager tells. Deduced from
//! `PluginHostConnection.cs:345-365,432-460` and `Cache.cs:41-91`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod image_memory;

use std::collections::BTreeMap;

use image_memory::{TestMemory, TestOpener, descriptor};
use ip_plugins::{
    HostEvent, ImageDescriptor, ImageError, Notification, PluginImages, PluginMetadata, RgbaImage,
    plugin_image_uri,
};

fn loaded(key: &str, plugin: &str, images: Vec<ImageDescriptor>) -> HostEvent {
    HostEvent::Loaded {
        key: key.to_owned(),
        plugins: vec![PluginMetadata {
            id: plugin.to_owned(),
            image_descriptors: images,
            ..PluginMetadata::default()
        }],
        containers: BTreeMap::new(),
    }
}

fn resized(key: &str, plugin: &str, image: ImageDescriptor) -> HostEvent {
    HostEvent::Notification {
        key: key.to_owned(),
        notification: Notification::ImageResize {
            plugin_id: plugin.to_owned(),
            image,
        },
    }
}

fn unloaded(key: &str, plugin: &str) -> HostEvent {
    HostEvent::Unloaded {
        key: key.to_owned(),
        plugin_ids: vec![plugin.to_owned()],
    }
}

fn first_byte(images: &PluginImages) -> Result<u8, ImageError> {
    let mut frame = RgbaImage::default();
    images.read("p", "canvas", &mut frame)?;
    Ok(frame.pixels[0])
}

/// The images of the plugin `p`, loaded on the host `k` over the memory `old`.
fn start() -> (TestOpener, PluginImages) {
    let opener = TestOpener::with("old", TestMemory::filled(2, 1, 0, [1, 0]));
    let images = PluginImages::new(Box::new(opener.clone()));
    let failures = images.apply(&loaded("k", "p", vec![descriptor("canvas", "old", 2, 1)]));
    assert!(failures.is_empty());
    (opener, images)
}

#[test]
fn a_loaded_image_is_opened_with_its_size_and_read_by_its_ids() {
    let (opener, images) = start();
    assert_eq!(opener.asked(), [("old".to_owned(), 32)]);
    assert_eq!(first_byte(&images).unwrap(), 1);
    let mut frame = RgbaImage::default();
    let missing = images.read("p", "other", &mut frame);
    assert!(matches!(missing, Err(ImageError::NoSuchImage)));
}

#[test]
fn a_resize_moves_the_image_to_the_new_memory() {
    let (opener, images) = start();
    opener.add("new", TestMemory::filled(3, 1, 0, [7, 0]));
    let failures = images.apply(&resized("k", "p", descriptor("canvas", "new", 3, 1)));
    assert!(failures.is_empty());
    assert_eq!(first_byte(&images).unwrap(), 7);
}

/// Two resizes close together: when the first notice arrives its memory is already closed.
#[test]
fn a_memory_that_cannot_be_opened_is_not_the_end_of_the_image() {
    let (opener, images) = start();
    let failures = images.apply(&resized("k", "p", descriptor("canvas", "gone", 3, 1)));
    assert_eq!(failures.len(), 1);
    assert_eq!(
        (&*failures[0].plugin_id, &*failures[0].image_id),
        ("p", "canvas")
    );
    assert!(matches!(failures[0].error, ImageError::Open(_)));
    assert!(matches!(first_byte(&images), Err(ImageError::NotOpen)));

    opener.add("new", TestMemory::filled(3, 1, 0, [7, 0]));
    images.apply(&resized("k", "p", descriptor("canvas", "new", 3, 1)));
    assert_eq!(first_byte(&images).unwrap(), 7);
}

#[test]
fn a_resize_of_an_image_nobody_loaded_is_ignored() {
    let (opener, images) = start();
    opener.add("new", TestMemory::filled(3, 1, 0, [7, 0]));
    for (key, plugin, id) in [
        ("k", "q", "canvas"),
        ("k", "p", "other"),
        ("j", "p", "canvas"),
    ] {
        let failures = images.apply(&resized(key, plugin, descriptor(id, "new", 3, 1)));
        assert!(failures.is_empty());
    }
    assert_eq!(opener.asked().len(), 1);
    assert_eq!(first_byte(&images).unwrap(), 1);
}

#[test]
fn the_images_of_an_unloaded_host_are_forgotten() {
    let (_, images) = start();
    // Another folder with a plugin of the same id: not its image.
    images.apply(&unloaded("j", "p"));
    assert_eq!(first_byte(&images).unwrap(), 1);
    images.apply(&unloaded("k", "p"));
    assert!(matches!(first_byte(&images), Err(ImageError::NoSuchImage)));
}

#[test]
fn the_value_of_an_image_entry_names_the_image() {
    let uri = |text| plugin_image_uri(text);
    assert_eq!(uri("plugin-image://p/canvas"), Some(("p", "canvas")));
    assert_eq!(uri("plugin-image://p/a/b"), Some(("p", "a/b")));
    assert_eq!(uri("plugin-image://p"), None);
    assert_eq!(uri("https://example.org/a.png"), None);
}

/// What a placeholder is sized from, also when the memory could not be opened.
#[test]
fn the_declared_size_of_an_image_is_kept_also_when_it_cannot_be_opened() {
    let (_, images) = start();
    assert_eq!(images.declared("p", "canvas"), Some((2, 1)));
    let gone = descriptor("canvas", "gone", 5, 4);
    assert_eq!(images.apply(&resized("k", "p", gone)).len(), 1);
    assert_eq!(images.declared("p", "canvas"), Some((5, 4)));
    images.apply(&unloaded("k", "p"));
    assert_eq!(images.declared("p", "canvas"), None);
}
