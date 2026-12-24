//! Whose turn it is, at which size and from which element a picture is drawn.

use std::collections::HashSet;
use std::time::Duration;

use ip_model::{Guid, ImageItem, ImageType};
use ip_ui::PictureSource;

/// A preview of a card is drawn again this often (`ProfilePreviewCoordinator`).
const ROUND: Duration = Duration::from_millis(500);
/// How many cards a round draws again.
const BATCH: usize = 3;

/// Whose turn it is among the cards.
#[derive(Default)]
pub(super) struct Rotation {
    next: usize,
    at: Option<Duration>,
}

impl Rotation {
    /// The cards to draw at `now`: those never drawn at once, and at each round the
    /// next three of the others.
    pub(super) fn due(
        &mut self,
        wanted: &[Guid],
        drawn: &HashSet<Guid>,
        now: Duration,
    ) -> Vec<Guid> {
        let new = wanted.iter().filter(|card| !drawn.contains(card));
        let mut due: Vec<Guid> = new.copied().collect();
        let round = self.at.is_none_or(|at| now >= at + ROUND);
        if round && !wanted.is_empty() {
            self.at = Some(now);
            for step in 0..BATCH.min(wanted.len()) {
                let card = wanted[(self.next + step) % wanted.len()];
                if !due.contains(&card) {
                    due.push(card);
                }
            }
            self.next = (self.next + BATCH) % wanted.len();
        }
        due
    }
}

/// The scale at which `width` by `height` fits `box_size`, never larger than it is.
pub(super) fn fit(width: f32, height: f32, box_size: [u32; 2]) -> f32 {
    let across = box_size[0] as f32 / width;
    let down = box_size[1] as f32 / height;
    across.min(down).min(1.0)
}

/// The element that shows `source` alone, at its own size.
pub(super) fn element(source: &PictureSource) -> ImageItem {
    let mut item = ImageItem::default();
    let image = &mut item.image;
    match source {
        PictureSource::Asset(name) => {
            (image.file_path, image.relative_path) = (Some(name.clone()), true);
        }
        PictureSource::File(path) => image.file_path = Some(path.clone()),
        PictureSource::Address(address) if address.starts_with("rtsp:") => {
            image.image_type = ImageType::Rtsp;
            image.rtsp_url = Some(address.clone());
        }
        PictureSource::Address(address) => {
            image.image_type = ImageType::Url;
            image.http_url = Some(address.clone());
        }
    }
    item
}
