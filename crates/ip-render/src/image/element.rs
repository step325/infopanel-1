//! The image items: what they show, their size, and what is drawn while it is missing.

use ip_eval::{http_image_address, sensor_image_visible};
use ip_model::{HttpImageItem, ImageProperties, ItemBase, SensorImageItem};

use super::draw::{self, Placement};
use super::found::Found;
use super::placeholder::placeholder;
use super::source::{Origin, is_url};
use super::store::Wanted;
use super::video::bar;
use crate::RenderError;
use crate::color::color;
use crate::placement::position;
use crate::scene::Painter;

/// `EvaluateSize` of one side, before the scale of the frame.
fn extent(set: i32, natural: i32, percent: i32) -> i32 {
    let size = if set != 0 { set } else { natural };
    (size as f32 * (percent as f32 / 100.0)) as i32
}

impl Painter<'_, '_> {
    pub(crate) fn image(
        &mut self,
        base: &ItemBase,
        image: &ImageProperties,
    ) -> Result<(), RenderError> {
        let origin = self.origin(image);
        self.shown(base, image, origin)
    }

    pub(crate) fn sensor_image(&mut self, item: &SensorImageItem) -> Result<(), RenderError> {
        // Out of range it is not even asked for, and expires.
        if !sensor_image_visible(item, self.context.text.snapshot) {
            return Ok(());
        }
        self.image(&item.base, &item.image)
    }

    /// The address an HTTP image shows now, which its sensor says.
    pub(crate) fn http_origin(&self, item: &HttpImageItem) -> Origin {
        let text = &self.context.text;
        let Some(address) = http_image_address(item, text.snapshot, text.locale) else {
            return Origin::Nothing;
        };
        match address.strip_prefix("plugin-image://") {
            Some(rest) => match rest.split_once('/') {
                Some((plugin, image)) => Origin::Plugin {
                    plugin: plugin.to_owned(),
                    image: image.to_owned(),
                },
                None => Origin::Nothing,
            },
            None if is_url(&address) => Origin::Path(address),
            None => Origin::Nothing,
        }
    }

    pub(crate) fn http_image(&mut self, item: &HttpImageItem) -> Result<(), RenderError> {
        let origin = self.http_origin(item);
        self.shown(&item.base, &item.image, origin)
    }

    /// Where the element goes, with the size of the picture when it has none.
    fn placed(&self, base: &ItemBase, image: &ImageProperties, natural: (i32, i32)) -> Placement {
        let scale = self.context.scale;
        let side = |set, natural| position(extent(set, natural, image.scale), scale);
        Placement {
            x: position(base.x, scale),
            y: position(base.y, scale),
            width: side(image.width, natural.0),
            height: side(image.height, natural.1),
            rotation: base.rotation,
            flip_x: false,
            opacity: 1.0,
        }
    }

    /// The placeholder in the place of a picture.
    fn card(&mut self, place: &Placement) -> Result<(), RenderError> {
        let card = placeholder(place.width, place.height)?;
        draw::picture(self.canvas, &card, place);
        Ok(())
    }

    fn shown(
        &mut self,
        base: &ItemBase,
        image: &ImageProperties,
        origin: Origin,
    ) -> Result<(), RenderError> {
        let wanted = Wanted {
            persistent: false,
            refresh_interval: image.refresh_interval,
            from_assets: false,
            volume: image.volume,
        };
        let found = self.find(origin, wanted)?;
        let natural = found.as_ref().map_or((0, 0), Found::size);
        let place = self.placed(base, image, natural);
        if place.width <= 0 || place.height <= 0 {
            return Ok(());
        }
        let Some(found) = found else {
            return self.card(&place);
        };
        let video = found.bar();
        let failed = matches!(found, Found::Unplayable);
        if !self.put(found, &place, image.cache)? {
            self.card(&place)?;
            // A failed video is kept by the C# as a failed picture is, layer and all.
            if !failed {
                return Ok(());
            }
        }
        // Over a failed load too.
        if image.layer {
            draw::layer(self.canvas, color(&image.layer_color)?, &place);
        }
        // `ShowPanel`, never in a preview.
        if let Some(video) = video.filter(|_| image.show_panel && !self.context.charts.preview) {
            let millis = self.context.utc_millis;
            bar::draw(self.canvas, &self.fonts.mgr, &place, &video, millis)?;
        }
        Ok(())
    }
}
