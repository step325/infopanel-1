//! The comparison of two pictures.

#![allow(clippy::unwrap_used)]

use ip_render::{Pixels, RenderError, compare};

fn grey(width: u32, height: u32, level: u8) -> Pixels {
    let data = [level, level, level, 255].repeat((width * height) as usize);
    Pixels::new(width, height, data).unwrap()
}

#[test]
fn equal_pictures_have_no_difference() {
    let comparison = compare(&grey(4, 3, 10), &grey(4, 3, 10), 0).unwrap();
    assert_eq!((comparison.max_delta, comparison.different), (0, 0));
    assert!(comparison.mean_delta.abs() < f64::EPSILON);
}

#[test]
fn pixels_over_the_tolerance_are_counted_and_marked_red() {
    let mut data = grey(2, 2, 100).data().to_vec();
    data[4] = 103; // blue of the second pixel
    data[8] = 101; // blue of the third, within the tolerance
    let actual = Pixels::new(2, 2, data).unwrap();
    let comparison = compare(&grey(2, 2, 100), &actual, 2).unwrap();
    assert_eq!((comparison.max_delta, comparison.different), (3, 1));
    assert!((comparison.mean_delta - 4.0 / 16.0).abs() < 1e-9);
    assert_eq!(&comparison.diff.data()[4..8], &[0, 0, 255, 255]);
    assert_ne!(&comparison.diff.data()[..4], &[0, 0, 255, 255]);
}

#[test]
fn pictures_of_different_size_cannot_be_compared() {
    let result = compare(&grey(2, 2, 0), &grey(2, 3, 0), 0);
    assert!(matches!(result, Err(RenderError::SizeMismatch { .. })));
}

#[test]
fn a_picture_survives_png() {
    let mut data = grey(3, 2, 40).data().to_vec();
    data[..4].copy_from_slice(&[0, 0, 0, 0]);
    data[4..8].copy_from_slice(&[64, 32, 16, 128]);
    let pixels = Pixels::new(3, 2, data).unwrap();
    let again = Pixels::from_png(&pixels.to_png().unwrap()).unwrap();
    assert_eq!(compare(&pixels, &again, 1).unwrap().different, 0);
}

#[test]
fn a_buffer_of_the_wrong_length_and_a_broken_png_are_refused() {
    assert!(Pixels::new(2, 2, vec![0; 15]).is_err());
    assert!(Pixels::from_png(b"not a picture").is_err());
}
