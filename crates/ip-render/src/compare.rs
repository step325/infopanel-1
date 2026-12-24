//! The difference between a picture and its reference.

use crate::{Pixels, RenderError};

/// What two pictures of one size differ by.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// The largest difference of one channel of one pixel.
    pub max_delta: u8,
    /// Pixels with a channel further than the tolerance.
    pub different: usize,
    /// Mean difference over all the channels of all the pixels.
    pub mean_delta: f64,
    /// The reference in dim grey, with the pixels over the tolerance in red.
    pub diff: Pixels,
}

fn marked(reference: &[u8], delta: u8, tolerance: u8) -> [u8; 4] {
    if delta > tolerance {
        return [0, 0, 255, 255];
    }
    let sum: u16 = reference.iter().take(3).map(|&c| u16::from(c)).sum();
    let grey = (sum / 9) as u8;
    [grey, grey, grey, 255]
}

/// Compares channel by channel, on the premultiplied pixels: the color of a fully
/// transparent pixel does not count.
pub fn compare(
    reference: &Pixels,
    actual: &Pixels,
    tolerance: u8,
) -> Result<Comparison, RenderError> {
    let expected = (reference.width(), reference.height());
    if expected != (actual.width(), actual.height()) {
        let actual = (actual.width(), actual.height());
        return Err(RenderError::SizeMismatch { expected, actual });
    }
    let (mut max_delta, mut different, mut sum) = (0, 0, 0_u64);
    let mut diff = Vec::with_capacity(reference.data().len());
    let (left, _) = reference.data().as_chunks::<4>();
    let (right, _) = actual.data().as_chunks::<4>();
    for (left, right) in left.iter().zip(right) {
        let deltas = left.iter().zip(right).map(|(a, b)| a.abs_diff(*b));
        let worst = deltas.clone().max().unwrap_or(0);
        sum += deltas.map(u64::from).sum::<u64>();
        max_delta = max_delta.max(worst);
        different += usize::from(worst > tolerance);
        diff.extend_from_slice(&marked(left, worst, tolerance));
    }
    Ok(Comparison {
        max_delta,
        different,
        mean_delta: sum as f64 / reference.data().len() as f64,
        diff: Pixels::new(expected.0, expected.1, diff)?,
    })
}
