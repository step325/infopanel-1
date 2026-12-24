//! Software brightness. Each driver family rounds in its own way.

use crate::{AlphaType, Frame, FrameError};

/// The arithmetic of one driver family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimming {
    /// Skia color matrix: Thermalright, Thermaltake, Jonsbo and JL.
    ColorMatrix,
    /// Multiply by `brightness / 100` as a float and truncate: DS339.
    Truncate,
    /// Integer `value * brightness / 100`, brightness capped at 99: VMAX.
    UpTo99,
    /// Integer `value * (brightness * 256 / 100) >> 8`: UYVY of the Linux port.
    Shift8,
}

impl Dimming {
    /// The dimmed value of one channel; `brightness` is at most 100.
    fn apply(self, value: u8, brightness: u8) -> u8 {
        let (v, level) = (u32::from(value), u32::from(brightness));
        let scale = f32::from(brightness) / 100.0;
        // None of the results exceeds the input, so the casts keep them whole.
        match self {
            Self::ColorMatrix if brightness < 100 => {
                let unit = f32::from(value) * (1.0 / 255.0);
                (unit * scale * 255.0).round_ties_even() as u8
            }
            Self::ColorMatrix => value,
            Self::Truncate => (f32::from(value) * scale) as u8,
            Self::UpTo99 => (v * level.min(99) / 100) as u8,
            Self::Shift8 => ((v * (level * 256 / 100)) >> 8) as u8,
        }
    }
}

impl Frame {
    /// Scales the color channels in place; `brightness` above 100 counts as 100.
    /// The frame keeps its version when the rule leaves every value unchanged.
    pub fn dim(&mut self, rule: Dimming, brightness: u8) -> Result<(), FrameError> {
        let format = self.format();
        if format.red_and_blue().is_none() {
            return Err(FrameError::Unsupported(format));
        }
        if self.alpha() != AlphaType::Opaque {
            return Err(FrameError::NotOpaque);
        }
        let level = brightness.min(100);
        let table: [u8; 256] = std::array::from_fn(|value| rule.apply(value as u8, level));
        if table
            .iter()
            .enumerate()
            .all(|(value, &out)| usize::from(out) == value)
        {
            return Ok(());
        }
        for pixel in self.data_mut().chunks_exact_mut(format.bytes_per_pixel()) {
            for channel in &mut pixel[..3] {
                *channel = table[usize::from(*channel)];
            }
        }
        Ok(())
    }
}
