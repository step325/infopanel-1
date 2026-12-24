//! A gauge made of images: the one of the value and, between two, the next faded over it.

use ip_eval::gauge_frame;
use ip_model::{GaugeItem, ImageItem};

use super::draw::Placement;
use super::found::Found;
use super::store::Wanted;
use crate::RenderError;
use crate::placement::position;
use crate::scene::Painter;

/// `(int)Math.Floor(side * percent / 100.0f * scale)`, which rounds differently from the
/// size of an image element.
fn side(set: i32, natural: i32, percent: i32, scale: f32) -> i32 {
    let side = if set != 0 { set } else { natural };
    (side.wrapping_mul(percent) as f32 / 100.0 * scale).floor() as i32
}

impl Painter<'_, '_> {
    pub(crate) fn gauge(&mut self, item: &GaugeItem) -> Result<(), RenderError> {
        // One needle per item, which every consumer of the frame shares.
        let state = self.images.gauges.entry(item.base.id).or_default();
        let now = self.context.charts.now;
        let Some(frame) = gauge_frame(item, self.context.text.snapshot, now, state) else {
            return Ok(());
        };
        // No placeholder: nothing until the first image is here.
        let Some(found) = self.gauge_image(frame.image)? else {
            return Ok(());
        };
        let natural = found.size();
        let scale = self.context.scale;
        let mut place = Placement {
            x: position(item.base.x, scale),
            y: position(item.base.y, scale),
            width: side(item.width, natural.0, item.scale, scale),
            height: side(item.height, natural.1, item.scale, scale),
            rotation: item.base.rotation,
            flip_x: item.flip_x,
            opacity: 1.0,
        };
        self.put(found, &place, true)?;
        if let Some((next, blend)) = frame.next.filter(|&(_, blend)| blend > 0.0)
            && let Some(found) = self.gauge_image(next)?
        {
            place.opacity = blend;
            self.put(found, &place, true)?;
        }
        Ok(())
    }

    /// The images of a gauge never expire, whatever their `Cache` says.
    fn gauge_image(&mut self, image: &ImageItem) -> Result<Option<Found>, RenderError> {
        let wanted = Wanted {
            persistent: true,
            refresh_interval: image.image.refresh_interval,
            from_assets: false,
            volume: image.image.volume,
        };
        let origin = self.origin(&image.image);
        self.find(origin, wanted)
    }
}
