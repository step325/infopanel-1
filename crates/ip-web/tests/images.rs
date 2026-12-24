//! The picture of a profile: taken from the shared frame, encoded once per version.

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::atomic::Ordering;
use std::thread;

use common::{Jpeg, Source, frame, get, start, start_with};
use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_web::Limits;

/// Color type and pixels of a PNG, decoded as stored.
fn decode(png: &[u8]) -> (png::ColorType, u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    (info.color_type, info.width, info.height, pixels)
}

/// The bitmap the oracle gave to Skia: row = alpha, column = a value not above it.
fn premultiplied_table() -> Frame {
    let mut data = Vec::with_capacity(256 * 256 * 4);
    for alpha in 0..=255_u8 {
        for x in 0..=255_u8 {
            let value = x.min(alpha);
            data.extend([value, value / 2, alpha - value, alpha]);
        }
    }
    Frame::new(
        256,
        256,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        data,
    )
    .unwrap()
}

#[test]
fn a_premultiplied_frame_is_stored_as_skia_stores_it() {
    let source = Source::with(&[("A", 256, 256)]);
    source.show(0, premultiplied_table());
    let server = start(&source);
    let answer = get(server.local_addr(), "/0/image");
    assert_eq!(answer.header("Content-Type"), Some("image/png"));
    let observed = decode(include_bytes!("data/skia-premultiplied.png"));
    let ours = decode(&answer.body);
    assert_eq!(
        (ours.0, ours.1, ours.2),
        (observed.0, observed.1, observed.2)
    );
    assert!(ours.3 == observed.3, "pixels differ from those of Skia");
}

#[test]
fn an_opaque_frame_is_stored_without_alpha_as_skia_does() {
    let data = [30, 20, 10, 255].repeat(8);
    let bgra = Frame::new(4, 2, PixelFormat::Bgra8888, AlphaType::Opaque, data).unwrap();
    let source = Source::with(&[("A", 4, 2)]);
    source.show(0, bgra);
    let server = start(&source);
    let ours = decode(&get(server.local_addr(), "/0/image").body);
    assert_eq!(ours, decode(include_bytes!("data/skia-opaque.png")));
}

#[test]
fn red_and_blue_keep_their_place_in_every_byte_order() {
    let formats = [
        (PixelFormat::Rgba8888, vec![200, 100, 50, 255]),
        (PixelFormat::Bgra8888, vec![50, 100, 200, 255]),
        (PixelFormat::Rgb888, vec![200, 100, 50]),
        (PixelFormat::Bgr888, vec![50, 100, 200]),
    ];
    let source = Source::with(&[("A", 1, 1)]);
    let server = start(&source);
    for (format, data) in formats {
        source.show(
            0,
            Frame::new(1, 1, format, AlphaType::Opaque, data).unwrap(),
        );
        let ours = decode(&get(server.local_addr(), "/0/image").body);
        assert_eq!(ours.3, [200, 100, 50], "{format:?}");
    }
}

#[test]
fn jpeg_comes_from_the_encoder_given_and_is_reused_until_the_frame_changes() {
    let jpeg = Jpeg::default();
    let source = Source::with(&[("A", 16, 8)]);
    source.show(0, frame(16, 8, 90));
    let server = start_with(&source, jpeg.clone(), Limits::default());
    let first = get(server.local_addr(), "/0/image?format=jpg");
    assert_eq!(first.header("Content-Type"), Some("image/jpeg"));
    let mut decoder = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(&first.body));
    let pixels = decoder.decode().unwrap();
    assert_eq!(decoder.dimensions(), Some((16, 8)));
    assert!(pixels[0].abs_diff(90) <= 2);
    let second = get(server.local_addr(), "/0/image?t=123&format=jpeg");
    assert_eq!(second.body, first.body);
    assert_eq!(jpeg.encoded.load(Ordering::SeqCst), 1);
    source.show(0, frame(16, 8, 200));
    assert_ne!(
        get(server.local_addr(), "/0/image?format=JPG").body,
        first.body
    );
    assert_eq!(jpeg.encoded.load(Ordering::SeqCst), 2);
}

#[test]
fn clients_asking_together_cause_one_encoding() {
    let jpeg = Jpeg {
        slow: true,
        ..Jpeg::default()
    };
    let source = Source::with(&[("A", 16, 8)]);
    source.show(0, frame(16, 8, 90));
    let server = start_with(&source, jpeg.clone(), Limits::default());
    let address = server.local_addr();
    thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(move || assert_eq!(get(address, "/0/image?format=jpg").status, 200));
        }
    });
    assert_eq!(jpeg.encoded.load(Ordering::SeqCst), 1);
}

#[test]
fn each_position_and_format_has_its_own_picture() {
    let source = Source::with(&[("A", 4, 2), ("B", 2, 2)]);
    source.show(0, frame(4, 2, 1));
    source.show(1, frame(2, 2, 2));
    let server = start(&source);
    let address = server.local_addr();
    assert_eq!(decode(&get(address, "/0/image").body).1, 4);
    assert_eq!(decode(&get(address, "/1/image?format=png").body).1, 2);
    assert_eq!(get(address, "/0/image?format=jpg").body[..2], [0xff, 0xd8]);
    assert_eq!(decode(&get(address, "/0/image").body).1, 4);
}

#[test]
fn a_removed_profile_is_gone_and_a_reorder_follows_the_position() {
    let source = Source::with(&[("A", 4, 2), ("B", 2, 2)]);
    source.show(0, frame(4, 2, 1));
    source.show(1, frame(2, 2, 2));
    let server = start(&source);
    let address = server.local_addr();
    assert_eq!(decode(&get(address, "/1/image").body).1, 2);
    source.profiles.lock().unwrap().remove(0);
    source.frames.lock().unwrap().remove(0);
    assert_eq!(get(address, "/1/image").status, 404);
    assert_eq!(decode(&get(address, "/0/image").body).1, 2);
}

#[test]
fn a_profile_not_drawn_yet_and_a_failing_encoder_are_errors_without_body() {
    let jpeg = Jpeg::default();
    let source = Source::with(&[("A", 4, 2)]);
    let server = start_with(&source, jpeg.clone(), Limits::default());
    let waiting = get(server.local_addr(), "/0/image");
    assert_eq!((waiting.status, waiting.body.len()), (503, 0));
    source.show(0, frame(4, 2, 1));
    jpeg.fail.store(true, Ordering::SeqCst);
    for _ in 0..2 {
        let failed = get(server.local_addr(), "/0/image?format=jpg");
        assert_eq!((failed.status, failed.body.len()), (500, 0));
    }
    // A live panel has a new frame at every drawing: the reason is told when it
    // appears, not at each of them.
    let told = [(0, "JPEG encoder: broken".to_owned())];
    for level in [2, 3] {
        source.show(0, frame(4, 2, level));
        get(server.local_addr(), "/0/image?format=jpg");
    }
    assert_eq!(*source.failures.lock().unwrap(), told);
    jpeg.fail.store(false, Ordering::SeqCst);
    assert_eq!(get(server.local_addr(), "/0/image?format=jpg").status, 200);
    // After a picture that could be made, the next failure is news again.
    jpeg.fail.store(true, Ordering::SeqCst);
    source.show(0, frame(4, 2, 4));
    get(server.local_addr(), "/0/image?format=jpg");
    assert_eq!(source.failures.lock().unwrap().len(), 2);
}

#[test]
fn a_frame_in_a_panel_format_is_refused() {
    let source = Source::with(&[("A", 4, 2)]);
    source.show(0, Frame::black(4, 2, PixelFormat::Rgb565Le).unwrap());
    let server = start(&source);
    assert_eq!(get(server.local_addr(), "/0/image").status, 500);
    // Another reason is told too.
    source.show(0, Frame::black(4, 2, PixelFormat::Rgb565Be).unwrap());
    assert_eq!(get(server.local_addr(), "/0/image").status, 500);
    assert_eq!(source.failures.lock().unwrap().len(), 2);
}
