//! Reading one image from its shared memory. The memories of the first test are observed
//! from `tools/oracle/plugin-image`, which runs the original writer; the protections against
//! a torn frame and a memory that cannot be trusted are our own: the original reader has none
//! (`ProxyPluginImage.cs:67-82`).

#![allow(clippy::unwrap_used, clippy::panic)]

mod image_memory;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use image_memory::{TestMemory, TestOpener, descriptor};
use ip_plugins::{ImageDescriptor, ImageError, ImageReader, RgbaImage};

/// The steps of the oracle: step, then name, width, height and the whole memory.
fn observed(step: &str) -> (ImageDescriptor, Arc<TestMemory>) {
    let file = include_str!("data/image_memory.tsv");
    let line = file.lines().find(|l| l.split('\t').next() == Some(step));
    let fields: Vec<&str> = line.unwrap().split('\t').collect();
    let hex = fields[4].as_bytes();
    let byte = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
    let bytes: Vec<u8> = hex.chunks(2).map(byte).collect();
    let (width, height) = (fields[2].parse().unwrap(), fields[3].parse().unwrap());
    (
        descriptor("canvas", fields[1], width, height),
        TestMemory::new(bytes),
    )
}

fn reader(
    descriptor: &ImageDescriptor,
    memory: Arc<TestMemory>,
) -> Result<ImageReader, ImageError> {
    ImageReader::open(&TestOpener::with(&descriptor.mmf_name, memory), descriptor)
}

fn read(descriptor: &ImageDescriptor, memory: Arc<TestMemory>) -> Result<RgbaImage, ImageError> {
    let mut frame = RgbaImage::default();
    reader(descriptor, memory)?.read_into(&mut frame)?;
    Ok(frame)
}

#[test]
fn observed_the_memory_of_the_original_writer_gives_premultiplied_rgba() {
    let blank = vec![0; 24];
    // Red, half transparent green, blue and a quarter of (200, 100, 50), then two empty.
    let first = [
        [255, 0, 0, 255],
        [0, 128, 0, 128],
        [0, 0, 255, 255],
        [50, 25, 13, 64],
        [0; 4],
        [0; 4],
    ];
    let mut second = vec![0; 20];
    second.extend([10, 20, 30, 255]);
    let cases = [
        ("created", 3, 2, blank.clone()),
        // Drawn and not yet published.
        ("drawn", 3, 2, blank),
        ("first", 3, 2, first.concat()),
        ("second", 3, 2, second),
        ("resized", 2, 1, vec![0; 8]),
        ("resized-first", 2, 1, vec![0, 0, 0, 0, 255, 255, 255, 255]),
    ];
    for (step, width, height, pixels) in cases {
        let (descriptor, memory) = observed(step);
        let frame = read(&descriptor, memory).unwrap();
        assert_eq!((frame.width, frame.height), (width, height), "{step}");
        assert_eq!(frame.pixels, pixels, "{step}");
    }
    assert_eq!(
        observed("resized").0.mmf_name,
        "InfoPanel.Image.1.wire.canvas.v1"
    );
}

#[test]
fn a_frame_published_during_the_copy_is_read_again() {
    let memory = TestMemory::filled(2, 1, 0, [1, 2]);
    let swaps = AtomicU32::new(0);
    memory.during_copies(move |bytes| {
        if swaps.fetch_add(1, Ordering::SeqCst) == 0 {
            // The plugin publishes buffer 1 and starts drawing over buffer 0.
            bytes[0] = 1;
            bytes[16..24].fill(9);
        }
    });
    let frame = read(&descriptor("i", "m", 2, 1), memory).unwrap();
    assert_eq!(frame.pixels, vec![2; 8]);
}

#[test]
fn a_memory_that_changes_at_every_copy_leaves_the_frame_as_it_was() {
    let memory = TestMemory::filled(2, 1, 0, [1, 2]);
    let mut reader = reader(&descriptor("i", "m", 2, 1), memory.clone()).unwrap();
    let mut frame = RgbaImage::default();
    reader.read_into(&mut frame).unwrap();
    memory.during_copies(|bytes| bytes[0] ^= 1);
    assert!(matches!(
        reader.read_into(&mut frame),
        Err(ImageError::Torn)
    ));
    assert_eq!((frame.width, frame.pixels), (2, vec![1; 8]));
}

#[test]
fn a_header_that_cannot_be_trusted_gives_no_frame() {
    type Expected = fn(&ImageError) -> bool;
    let cases: [(usize, u32, Expected); 4] = [
        (0, 7, |e| matches!(e, ImageError::BadIndex(7))),
        (4, 0, |e| matches!(e, ImageError::Empty)),
        (8, 0, |e| matches!(e, ImageError::Empty)),
        (4, 9, |e| {
            matches!(
                e,
                ImageError::HeaderMismatch {
                    width: 9,
                    height: 1
                }
            )
        }),
    ];
    for (offset, value, expected) in cases {
        let memory = TestMemory::filled(2, 1, 0, [1, 2]);
        memory.change(|b| b[offset..offset + 4].copy_from_slice(&value.to_le_bytes()));
        let error = read(&descriptor("i", "m", 2, 1), memory).unwrap_err();
        assert!(expected(&error), "{offset}={value}: {error}");
    }
}

#[test]
fn a_descriptor_that_cannot_be_trusted_opens_nothing() {
    let good = descriptor("i", "m", 2, 1);
    let cases = [
        (0, 1, good.buffer_size),
        (2, -1, good.buffer_size),
        (2, 1, good.buffer_size - 1),
        (2, 1, -1),
        (i32::MAX, i32::MAX, i64::MAX),
        (16_385, 1, i64::MAX),
    ];
    for (width, height, buffer_size) in cases {
        let wrong = ImageDescriptor {
            width,
            height,
            buffer_size,
            ..good.clone()
        };
        let opener = TestOpener::with("m", TestMemory::filled(2, 1, 0, [1, 2]));
        let refused = ImageReader::open(&opener, &wrong);
        assert!(
            matches!(refused, Err(ImageError::Descriptor { .. })),
            "{width}x{height}"
        );
        assert!(opener.asked().is_empty());
    }
}

#[test]
fn a_memory_smaller_than_it_should_be_is_refused() {
    let memory = TestMemory::filled(1, 1, 0, [1, 2]);
    let refused = reader(&descriptor("i", "m", 2, 1), memory);
    assert!(matches!(refused, Err(ImageError::ShortMemory)));
}

#[test]
fn the_two_buffers_of_the_caller_are_reused() {
    let memory = TestMemory::filled(2, 1, 0, [1, 2]);
    let mut reader = reader(&descriptor("i", "m", 2, 1), memory).unwrap();
    let mut frame = RgbaImage::default();
    let mut at = Vec::new();
    for _ in 0..4 {
        reader.read_into(&mut frame).unwrap();
        at.push(frame.pixels.as_ptr());
    }
    assert_eq!((at[0], at[1]), (at[2], at[3]));
}
