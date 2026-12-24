//! Frames and times against what `tools/oracle/images` records of `LockedImage`.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use skia_safe::Image;
use skia_safe::image::CachingHint;

use super::Animation;
use crate::Pixels;

const PROFILE: &str = "assets/00000000-0000-0000-0000-000000000000";

fn data(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/images");
    folder.join(name)
}

fn open(file: &str) -> Animation {
    let bytes = fs::read(data(PROFILE).join(file)).unwrap();
    Animation::new(&bytes, Duration::ZERO).unwrap()
}

fn bgra(image: &Image) -> Vec<u8> {
    let (width, height) = (image.width(), image.height());
    let mut data = vec![0; width as usize * height as usize * 4];
    let target = crate::surface::info(width, height);
    let row = width as usize * 4;
    assert!(image.read_pixels(&target, &mut data, row, (0, 0), CachingHint::Disallow));
    data
}

/// The frames side by side, as blue, green, red, alpha, premultiplied.
fn strip(animation: &mut Animation) -> Vec<Vec<u8>> {
    let size = animation.size();
    (0..animation.frames())
        .map(|index| {
            let image = animation.scaled(index, size, false, Duration::ZERO);
            bgra(&image.unwrap())
        })
        .collect()
}

fn reference(name: &str, index: usize, width: usize) -> Vec<u8> {
    let bytes = fs::read(data(&format!("composed-{name}.png"))).unwrap();
    let pixels = Pixels::from_png(&bytes).unwrap();
    let rows = pixels.data().chunks_exact(pixels.width() as usize * 4);
    rows.flat_map(|row| &row[index * width * 4..(index + 1) * width * 4])
        .copied()
        .collect()
}

#[test]
fn the_frame_at_each_time_is_the_one_observed() {
    let rows = fs::read_to_string(data("timing.tsv")).unwrap();
    for row in rows.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = row.split('\t').collect();
        let mut animation = open(fields[0]);
        assert_eq!(animation.frames().to_string(), fields[1], "{}", fields[0]);
        assert_eq!(animation.total().to_string(), fields[2], "{}", fields[0]);
        for pair in fields[3].split(' ') {
            let (millis, frame) = pair.split_once(':').unwrap();
            let now = Duration::from_millis(millis.parse().unwrap());
            let found = animation.frame_at(now).to_string();
            assert_eq!(found, frame, "{} at {millis}", fields[0]);
        }
    }
}

#[test]
fn frames_without_disposal_oddities_are_those_observed() {
    for name in ["keep.gif", "sprite.gif", "anim.webp"] {
        let mut animation = open(name);
        let width = animation.size().0 as usize;
        let stem = name.split('.').next().unwrap();
        for (index, frame) in strip(&mut animation).into_iter().enumerate() {
            assert!(
                frame == reference(stem, index, width),
                "{name} frame {index}"
            );
        }
    }
}

const CLEAR: [u8; 4] = [0, 0, 0, 0];
const RED: [u8; 4] = [30, 30, 220, 255];
const GREEN: [u8; 4] = [60, 180, 30, 255];
const BLUE: [u8; 4] = [220, 60, 40, 255];
const YELLOW: [u8; 4] = [40, 220, 240, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
/// One pixel in the background and in each of the squares of `dispose.gif`.
const PLACES: [(usize, usize); 5] = [(0, 0), (4, 4), (14, 4), (4, 11), (16, 11)];

/// The rules of the format, not the original: there frame 1 loses the background and the
/// decoder refuses the frames from the third on, which takes the whole frame of the
/// profile with it.
#[test]
fn frames_are_disposed_of_after_they_are_shown() {
    let expected = [
        [RED, RED, RED, RED, RED],
        [RED, GREEN, RED, RED, RED],
        [RED, CLEAR, BLUE, RED, RED],
        [RED, CLEAR, RED, YELLOW, RED],
        [RED, CLEAR, RED, YELLOW, WHITE],
    ];
    let pixels = |frame: &[u8]| {
        PLACES.map(|(x, y)| {
            let at = (y * 24 + x) * 4;
            [frame[at], frame[at + 1], frame[at + 2], frame[at + 3]]
        })
    };
    let mut animation = open("dispose.gif");
    let frames = strip(&mut animation);
    for (index, frame) in frames.iter().enumerate() {
        assert_eq!(pixels(frame), expected[index], "frame {index}");
    }
    // Asked out of order, twice or going back, a frame is always the same.
    for index in [4, 2, 2, 3, 0, 4] {
        let image = animation.scaled(index, (24, 16), false, Duration::ZERO);
        let frame = bgra(&image.unwrap());
        assert!(frame == frames[index], "frame {index} again");
    }
}

#[test]
fn a_long_animation_keeps_one_resized_frame_and_shows_the_same_ones() {
    let mut animation = open("long.gif");
    let size = (48, 32);
    let mut draw = |index, keep| {
        let image = animation.scaled(index, size, keep, Duration::ZERO);
        bgra(&image.unwrap())
    };
    let first: Vec<_> = (0..10).map(|index| draw(index, false)).collect();
    assert_ne!(first[0], first[9]);
    for index in (0..10).chain(0..10) {
        assert!(draw(index, true) == first[index], "frame {index}");
    }
    assert_eq!(animation.kept(size), 1);
}

/// Decoding a large picture only to fail takes as long as decoding it whole.
#[test]
fn a_frame_that_cannot_be_decoded_is_tried_once() {
    let mut animation = open("broken.png");
    assert!(!animation.known_bad(0));
    assert!(!animation.decodes());
    assert!(animation.known_bad(0));
    let size = animation.size();
    let again = animation.scaled(0, size, true, Duration::ZERO);
    assert!(again.is_err());
}

/// A photo of a telephone has more pixels than are held: a JPEG is decoded at a
/// fraction of its size, which the C# does not need to do.
#[test]
fn a_still_picture_over_the_limit_is_decoded_reduced_where_the_format_allows() {
    let bytes = fs::read(data(PROFILE).join("photo.jpg")).unwrap();
    let mut reduced = Animation::within(&bytes, Duration::ZERO, 400).unwrap();
    // The element still takes the size of the file.
    assert_eq!(reduced.size(), (48, 32));
    let drawn = |animation: &mut Animation, size| {
        let image = animation.scaled(0, size, false, Duration::ZERO).unwrap();
        ((image.width(), image.height()), bgra(&image))
    };
    let (size, small) = drawn(&mut reduced, (20, 13));
    assert_eq!(size, (20, 13));
    let (_, full) = drawn(&mut open("photo.jpg"), (20, 13));
    let centre = (6 * 20 + 10) * 4;
    for channel in centre..centre + 3 {
        assert!(small[channel].abs_diff(full[channel]) <= 16);
    }
    // At a size that cannot be held either, the decoded picture is stretched as drawn.
    assert_eq!(drawn(&mut reduced, (48, 32)).0, (24, 16));
    assert!(
        reduced
            .scaled(0, (4000, 4000), false, Duration::ZERO)
            .is_err()
    );
    let png = fs::read(data(PROFILE).join("alpha.png")).unwrap();
    assert!(Animation::within(&png, Duration::ZERO, 400).is_err());
}
