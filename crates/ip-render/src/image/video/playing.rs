//! One open video: its latest picture and what its bar says.

use std::time::Duration;

use ip_video::{PlayerState, VideoPlayer};
use skia_safe::{AlphaType, ColorType, Data, Image, ImageInfo, images};

use super::Shot;
use super::bar::Bar;

/// For this long the loudest element that shows a video stays the loudest.
const HEARD: Duration = Duration::from_secs(1);

/// What has gone wrong with a video that was open.
pub(super) struct Trouble {
    pub(super) reason: String,
    /// It never gave a picture and is no longer tried.
    pub(super) given_up: bool,
}

pub(super) struct Playing {
    player: VideoPlayer,
    /// The picture last drawn, with its number and its instant.
    picture: Option<(u64, Duration, Image)>,
    /// The highest volume of the elements lately, and when.
    loudest: (i32, Duration),
    /// A trouble has been told already.
    told: bool,
}

/// The picture of a frame for Skia, copied once however often it is drawn.
fn copied(width: u32, height: u32, pixels: &[u8]) -> Option<Image> {
    let size = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
    let info = ImageInfo::new(size, ColorType::BGRA8888, AlphaType::Opaque, None);
    let row = usize::try_from(width).ok()?.checked_mul(4)?;
    images::raster_from_data(&info, Data::new_copy(pixels), row)
}

impl Playing {
    pub(super) fn new(player: VideoPlayer) -> Self {
        Self {
            player,
            picture: None,
            loudest: (0, Duration::ZERO),
            told: false,
        }
    }

    /// The size of the video, as it is shown.
    pub(super) fn size(&self) -> (i32, i32) {
        let size = self.player.info().size;
        let side = |side: u32| i32::try_from(side).unwrap_or(i32::MAX);
        (side(size.width), side(size.height))
    }

    /// Whether the first frame is still to come.
    pub(super) fn waiting(&self) -> bool {
        let failed = matches!(self.player.state(), PlayerState::Failed(_));
        !failed && self.player.latest().is_none()
    }

    /// Waits for the first frame; `false` when the time runs out.
    pub(super) fn wait(&self, limit: Duration) -> bool {
        if self.waiting() {
            self.player.wait_newer(0, limit);
        }
        !self.waiting()
    }

    fn take_latest(&mut self) {
        let Some(frame) = self.player.latest() else {
            return;
        };
        let known = self.picture.as_ref().map(|(number, ..)| *number);
        if known == Some(frame.sequence) {
            return;
        }
        let picture = &frame.picture;
        if let Some(image) = copied(picture.width(), picture.height(), picture.data()) {
            self.picture = Some((frame.sequence, frame.position, image));
        }
    }

    fn volume(&mut self, volume: i32, now: Duration) -> i32 {
        let (best, at) = self.loudest;
        if volume >= best || now.saturating_sub(at) >= HEARD {
            self.loudest = (volume.max(0), now);
        }
        self.loudest.0
    }

    /// What to show now, and a trouble not told yet.
    pub(super) fn shot(&mut self, volume: i32, now: Duration) -> (Shot, Option<Trouble>) {
        self.take_latest();
        let state = self.player.state();
        let info = self.player.info();
        let shot = Shot {
            size: self.size(),
            picture: self.picture.as_ref().map(|(.., image)| image.clone()),
            bar: Bar {
                position: self.picture.as_ref().map(|p| p.1).unwrap_or_default(),
                duration: info.duration.unwrap_or_default(),
                frame_rate: info.frame_rate.per_second(),
                volume: self.volume(volume, now),
                playing: state == PlayerState::Playing,
            },
        };
        let trouble = match state {
            PlayerState::Failed(reason) => Some((reason, true)),
            PlayerState::Retrying(reason) if !self.told => Some((reason, false)),
            _ => None,
        };
        self.told |= trouble.is_some();
        let trouble = trouble.map(|(reason, given_up)| Trouble { reason, given_up });
        (shot, trouble)
    }
}
