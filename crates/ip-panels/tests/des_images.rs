//! The pictures: quality, the hard limit of the Lian Li, the layers of its
//! start. The limit of 512,000 bytes is that of the C#, which drops the frame
//! and ends the panel; lowering the quality instead is ours.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;

use des::{BLACK, Bench, RED, answer, commands, level, red};
use ip_frame::JpegError;
use ip_panels::{PanelError, lianli};

/// The length in bytes 8..12 of the last picture command.
fn last_length(bench: &Bench) -> usize {
    let sent = commands(&bench.panel);
    let picture = sent.iter().rev().find(|c| c[0] == 101).unwrap();
    u32::from_be_bytes(picture[8..12].try_into().unwrap()) as usize
}

#[test]
fn a_lian_li_starts_by_clearing_both_of_its_layers() {
    let bench = Bench::new(true);
    bench.open().ok().unwrap();
    assert_eq!(bench.encoder.calls(), [(480, 1920, [0, 0, 0, 255], 95)]);
    let sent = bench.panel.sent();
    let transfers: Vec<_> = sent.iter().filter(|data| data.len() > 512).collect();
    let png = include_bytes!("../src/lianli/assets/clear-480x1920.png");
    assert_eq!(transfers[0][512..], png[..]);
    assert_eq!(transfers[1].len(), 512 + BLACK);
}

#[test]
fn every_lian_li_has_a_transparent_layer_of_its_size() {
    for model in &lianli::MODELS {
        let bench = Bench::of(true, model);
        bench.open().ok().unwrap();
        let sent = bench.panel.sent();
        let png = sent.iter().find(|data| data.len() > 512).unwrap();
        // Width and height of the IHDR chunk.
        let size = |at: usize| u32::from_be_bytes(png[512 + at..][..4].try_into().unwrap());
        assert_eq!((size(16), size(20)), (model.width, model.height));
    }
}

#[test]
fn the_saved_quality_is_used_and_a_frame_is_encoded_once() {
    let bench = Bench::new(false);
    let mut session = bench.open().ok().unwrap();
    for _ in 0..3 {
        answer(&bench.panel, Some(&level(0)));
    }
    let frame = red(480, 1920);
    session.send(&frame, bench.context()).unwrap();
    session.send(&frame, bench.context()).unwrap();
    session.set_jpeg_quality(70);
    session.send(&frame, bench.context()).unwrap();
    assert_eq!(bench.encoder.qualities(), [90, 70]);
    assert_eq!(last_length(&bench), RED);
}

#[test]
fn a_lian_li_picture_above_512000_bytes_is_encoded_again() {
    let bench = Bench::new(true);
    let mut session = bench.open().ok().unwrap();
    bench
        .encoder
        .resize(|quality| if quality > 60 { 512_001 } else { 512_000 });
    answer(&bench.panel, Some(&level(0)));
    session.send(&red(480, 1920), bench.context()).unwrap();
    assert_eq!(bench.encoder.qualities()[1..], [90, 75, 60]);
    assert_eq!(last_length(&bench), 512_000);
}

#[test]
fn a_picture_that_never_fits_is_not_sent_and_not_encoded_twice() {
    let bench = Bench::new(true);
    let mut session = bench.open().ok().unwrap();
    bench.encoder.resize(|_| 512_001);
    let before = commands(&bench.panel).len();
    let frame = red(480, 1920);
    for _ in 0..2 {
        let refused = session.send(&frame, bench.context());
        let too_large = matches!(refused, Err(PanelError::Jpeg(JpegError::TooLarge { .. })));
        assert!(too_large, "{refused:?}");
    }
    assert_eq!(commands(&bench.panel).len(), before);
    assert_eq!(bench.encoder.qualities()[1..], [90, 75, 60, 45, 30, 15, 10]);
}

#[test]
fn a_turing_picture_has_no_limit() {
    let bench = Bench::new(false);
    let mut session = bench.open().ok().unwrap();
    bench.encoder.resize(|_| 900_000);
    answer(&bench.panel, Some(&level(0)));
    session.send(&red(480, 1920), bench.context()).unwrap();
    assert_eq!(last_length(&bench), 900_000);
}
