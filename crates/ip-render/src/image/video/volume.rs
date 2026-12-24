//! The volume the bar of a video shows: that of the loudest element showing it, as
//! `LockedImage.UpdateVolume` says, over all the profiles.
//!
//! The elements are collected while a frame is drawn and count from the end of it, so a
//! change shows one frame late.

use std::collections::HashMap;
use std::time::Duration;

use ip_model::Guid;

/// A profile not drawn for this long no longer counts.
const HEARD: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(super) struct Heard {
    /// The loudest of the frame being drawn.
    drawing: Option<i32>,
    /// The loudest of the last frame of each profile, and when it was drawn.
    frames: HashMap<Guid, (i32, Duration)>,
}

impl Heard {
    /// An element of this volume draws the video.
    pub(super) fn add(&mut self, volume: i32) {
        self.drawing = self.drawing.max(Some(volume.max(0)));
    }

    /// The frame of `profile`, drawn at `now`, is over.
    pub(super) fn end_frame(&mut self, profile: Guid, now: Duration) {
        match self.drawing.take() {
            Some(volume) => self.frames.insert(profile, (volume, now)),
            None => self.frames.remove(&profile),
        };
        self.frames
            .retain(|_, (_, at)| now.saturating_sub(*at) < HEARD);
    }

    /// Throws away what was collected for a frame that does not count, as a preview.
    pub(super) fn discard(&mut self) {
        self.drawing = None;
    }

    /// The volume to show; before any frame is over, that of the one being drawn.
    pub(super) fn shown(&self) -> i32 {
        let over = self.frames.values().map(|&(volume, _)| volume).max();
        over.or(self.drawing).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ip_model::Guid;

    use super::Heard;

    fn frame(heard: &mut Heard, profile: u8, at: u64, volumes: &[i32]) -> i32 {
        let now = Duration::from_millis(at);
        for &volume in volumes {
            heard.add(volume);
        }
        let shown = heard.shown();
        heard.end_frame(Guid::from_bytes([profile; 16]), now);
        shown
    }

    #[test]
    fn a_volume_turned_down_is_shown_from_the_next_frame_at_the_latest() {
        let mut heard = Heard::default();
        assert_eq!(frame(&mut heard, 1, 0, &[80, 30]), 80);
        frame(&mut heard, 1, 30, &[20, 10]);
        assert_eq!(frame(&mut heard, 1, 60, &[20, 10]), 20);
        frame(&mut heard, 1, 90, &[]);
        assert_eq!(frame(&mut heard, 1, 120, &[5]), 5);
    }

    /// As `UpdateVolume`, over the elements of every profile; one no longer drawn drops
    /// out after a while.
    #[test]
    fn the_loudest_element_of_all_the_profiles_drawn_lately_is_shown() {
        let mut heard = Heard::default();
        frame(&mut heard, 1, 0, &[70]);
        frame(&mut heard, 2, 10, &[40]);
        assert_eq!(frame(&mut heard, 1, 30, &[70]), 70);
        assert_eq!(frame(&mut heard, 2, 40, &[40]), 70);
        assert_eq!(frame(&mut heard, 2, 2000, &[40]), 70);
        assert_eq!(frame(&mut heard, 2, 2030, &[40]), 40);
    }
}
