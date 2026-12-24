//! How a picture of the helper is compared with the canvas of the oracle.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use ip_svg::Picture;

/// The canvas of the oracle, its background and where the box is on it.
pub const CANVAS: (i32, i32) = (100, 80);
pub const BACKGROUND: [u8; 3] = [0x10, 0x14, 0x18];
const PLACE: (i32, i32) = (30, 20);
/// How far a channel may be on an edge, which two renderers antialias otherwise.
const ON_AN_EDGE: u8 = 48;
/// How far it may be inside an area of one color, where there is nothing to antialias.
const INSIDE: u8 = 3;

/// Red, green and blue of the canvas of the oracle.
pub fn expected(file: &PathBuf) -> Vec<[u8; 3]> {
    let decoder = png::Decoder::new(std::io::BufReader::new(fs::File::open(file).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    assert_eq!((info.width as i32, info.height as i32), CANVAS);
    let step = info.color_type.samples();
    let pixels = data[..info.buffer_size()].chunks_exact(step);
    pixels.map(|p| [p[0], p[1], p[2]]).collect()
}

/// The picture over the background, where the program would put it.
pub fn composed(picture: &Picture) -> Vec<[u8; 3]> {
    let mut canvas = vec![BACKGROUND; (CANVAS.0 * CANVAS.1) as usize];
    let [left, top, ..] = picture.margins.map(|margin| margin as i32);
    let width = picture.width() as usize;
    for (at, pixel) in picture.pixels.as_chunks::<4>().0.iter().enumerate() {
        let x = PLACE.0 - left + (at % width) as i32;
        let y = PLACE.1 - top + (at / width) as i32;
        if (0..CANVAS.0).contains(&x) && (0..CANVAS.1).contains(&y) {
            let under = &mut canvas[(y * CANVAS.0 + x) as usize];
            let left_of = 255 - u32::from(pixel[3]);
            for channel in 0..3 {
                // Premultiplied BGRA over an opaque color.
                let over = u32::from(pixel[2 - channel]);
                let value = over + (u32::from(under[channel]) * left_of + 127) / 255;
                under[channel] = value.min(255) as u8;
            }
        }
    }
    canvas
}

/// The places of the 3 by 3 pixels around `at` that are on the canvas.
fn around(at: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (at as i32 % CANVAS.0, at as i32 / CANVAS.0);
    let near = (-1..=1).flat_map(move |down| (-1..=1).map(move |across| (x + across, y + down)));
    let inside = near.filter(|&(x, y)| (0..CANVAS.0).contains(&x) && (0..CANVAS.1).contains(&y));
    inside.map(|(x, y)| (y * CANVAS.0 + x) as usize)
}

/// How many pixels of `one` have nothing like them within one pixel in `other`: edges
/// antialiased otherwise do not count, shapes, colors and places do. Inside an area of
/// one color of `one` the same pixel of `other` must be that color.
pub fn unmatched(one: &[[u8; 3]], other: &[[u8; 3]]) -> usize {
    let near = |a: [u8; 3], b: [u8; 3], by| (0..3).all(|c| a[c].abs_diff(b[c]) <= by);
    let found = |at: usize| {
        let flat = around(at).all(|there| one[there] == one[at]);
        if flat {
            near(one[at], other[at], INSIDE)
        } else {
            around(at).any(|there| near(one[at], other[there], ON_AN_EDGE))
        }
    };
    (0..one.len()).filter(|&at| !found(at)).count()
}
