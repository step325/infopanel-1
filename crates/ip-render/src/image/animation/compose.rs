//! The frames of an animation, composed by the rules of the formats: what a frame leaves
//! behind depends on its disposal, after it has been shown.
//!
//! `LockedImage` applies the disposal of a frame before drawing it, so parts of a picture
//! vanish, and lets the codec fail on some files, which throws out of the whole frame of
//! the profile. Neither is kept.

use skia_safe::codec::{self, codec_animation::DisposalMethod};

use super::Animation;
use crate::RenderError;

impl Animation {
    /// Whether the first frame decodes whole.
    pub(crate) fn decodes(&mut self) -> bool {
        self.compose(0).is_ok()
    }

    /// Puts frame `index` in `self.frame`. It is the same whatever was asked before.
    pub(super) fn compose(&mut self, index: usize) -> Result<(), RenderError> {
        if self.shown == Some(index) {
            return Ok(());
        }
        if self.bad.contains(&index) {
            return Err(RenderError::Picture("decode"));
        }
        if self.held.is_some_and(|held| held >= index) {
            self.held = None;
        }
        self.shown = None;
        for at in self.held.map_or(0, |held| held + 1)..=index {
            if let Err(error) = self.step(at, index) {
                self.bad.insert(index);
                return Err(error);
            }
        }
        self.shown = Some(index);
        Ok(())
    }

    /// Decodes frame `at` on the way to `wanted`.
    fn step(&mut self, at: usize, wanted: usize) -> Result<(), RenderError> {
        let info = self.codec.get_frame_info(at);
        let passing =
            info.is_some_and(|info| info.disposal_method == DisposalMethod::RestorePrevious);
        // What it draws is taken back before the next frame.
        if passing && at != wanted {
            return Ok(());
        }
        // The frame this one is drawn over, if any.
        let required = info.and_then(|info| usize::try_from(info.required_frame).ok());
        let prior = required.and_then(|first| self.held.filter(|&held| held >= first));
        let row = self.info.min_row_bytes();
        self.frame.clear();
        match prior {
            Some(_) => self.frame.extend_from_slice(&self.canvas),
            None => self.frame.resize(self.info.compute_byte_size(row), 0),
        }
        let options = codec::Options {
            frame_index: at,
            prior_frame: prior,
            ..codec::Options::default()
        };
        let result =
            self.codec
                .get_pixels_with_options(&self.info, &mut self.frame, row, Some(&options));
        if result != codec::Result::Success {
            self.held = None;
            return Err(RenderError::Picture("decode"));
        }
        // A still picture has nothing to draw over it.
        if !passing && self.frames() > 1 {
            self.canvas.clone_from(&self.frame);
            self.held = Some(at);
        }
        Ok(())
    }
}

#[cfg(test)]
impl Animation {
    /// Whether frame `index` is remembered as one that does not decode.
    pub(crate) fn known_bad(&self, index: usize) -> bool {
        self.bad.contains(&index)
    }
}
