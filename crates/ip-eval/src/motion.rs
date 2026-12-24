//! What a chart remembers from one frame to the next: its automatic scale and the value
//! it is moving from.

use std::time::Duration;

/// How much of the way to the samples the scale closes at each frame.
const CONTRACT: f64 = 0.05;
/// A narrower scale is widened.
const MIN_SPAN: f64 = 1e-6;
/// The C# forgets the scale after this long without a frame.
const RANGE_LIFE: Duration = Duration::from_secs(30);
/// And the shown value after this long.
const VALUE_LIFE: Duration = Duration::from_secs(5);
/// Closer than this to the target, the value jumps on it.
const TOLERANCE: f64 = 0.001;

/// The memory of one chart item, kept by the caller between frames.
#[derive(Debug, Clone, Default)]
pub struct ChartMotion {
    range: Option<((f64, f64), Duration)>,
    shown: Option<(f64, Duration)>,
}

fn kept<T: Copy>(memory: Option<(T, Duration)>, now: Duration, life: Duration) -> Option<T> {
    let (value, since) = memory?;
    (now.saturating_sub(since) < life).then_some(value)
}

/// Lowest and highest of the samples that are finite numbers. The others would stay in
/// the scale for ever.
fn extremes(samples: &[f64]) -> Option<(f64, f64)> {
    let finite = samples.iter().copied().filter(|v| v.is_finite());
    finite.fold(None, |found, v| {
        let (min, max) = found.unwrap_or((v, v));
        Some((min.min(v), max.max(v)))
    })
}

impl ChartMotion {
    /// Nothing in it is still alive, as when both caches of the C# have dropped the
    /// item: the caller may throw it away.
    pub fn is_forgotten(&self, now: Duration) -> bool {
        kept(self.range, now, RANGE_LIFE).is_none() && kept(self.shown, now, VALUE_LIFE).is_none()
    }

    /// `ResolveAutoRange`: new extremes widen the scale at once, it narrows slowly.
    pub(crate) fn range(
        &mut self,
        samples: &[f64],
        user: (f64, f64),
        auto: bool,
        now: Duration,
    ) -> (f64, f64) {
        let Some((low, high)) = extremes(samples).filter(|_| auto) else {
            return user;
        };
        let range = match kept(self.range, now, RANGE_LIFE) {
            Some((min, max)) => {
                let min = if low < min {
                    low
                } else {
                    min + (low - min) * CONTRACT
                };
                let max = if high > max {
                    high
                } else {
                    max + (high - max) * CONTRACT
                };
                if max - min < MIN_SPAN {
                    let middle = 0.5 * (min + max);
                    (middle - 0.5, middle + 0.5)
                } else {
                    (min, max)
                }
            }
            // A flat window says nothing about the scale.
            None if high - low < MIN_SPAN => user,
            None => (low, high),
        };
        self.range = Some((range, now));
        range
    }

    /// `InterpolateWithCycles` from the value of the last frame, which starts at 0.
    pub(crate) fn approach(&mut self, target: f64, cycles: i32, now: Duration) -> f64 {
        let from = kept(self.shown, now, VALUE_LIFE).unwrap_or(0.0);
        let distance = (target - from).abs();
        let value = if cycles <= 0 || distance <= TOLERANCE {
            target
        } else {
            let left = (TOLERANCE / distance).powf(1.0 / f64::from(cycles));
            from + (target - from) * (1.0 - left).clamp(0.0, 1.0)
        };
        self.shown = Some((value, now));
        value
    }
}
