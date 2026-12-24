//! `EvaluateBounds` of each kind of item: the rectangle that marks it, in pixels of the
//! profile, without rotation and without the scale of the frame. It is not always what
//! is drawn.

use ip_eval::{TableContent, TextContent, sensor_image_visible, text_content};
use ip_model::{DisplayItem, GaugeImage, GaugeItem, ImageProperties, ItemBase};
use ip_model::{TableSensorItem, TextStyle};
use skia_safe::Rect;

use crate::RenderError;
use crate::image::Origin;
use crate::placement::position;
use crate::scene::Painter;
use crate::text::{TextRequest, request};

/// From the position of the item.
fn sized(base: &ItemBase, width: f32, height: f32) -> Rect {
    let (x, y) = (base.x as f32, base.y as f32);
    Rect::new(x, y, x + width, y + height)
}

/// A text aligned to the right without a width ends at its position.
fn placed(base: &ItemBase, style: &TextStyle, width: f32, height: f32) -> Rect {
    let mut rect = sized(base, width, height);
    if style.width == 0 && style.right_align {
        let left = (base.x as f32 - width) as i32 as f32;
        rect = Rect::new(left, rect.top, left + width, rect.bottom);
    }
    rect
}

impl Painter<'_, '_> {
    /// `None` for an item that shows nothing to mark.
    pub(crate) fn bounds(&mut self, item: &DisplayItem) -> Result<Option<Rect>, RenderError> {
        let chart = |base, width: i32, height: i32| Some(sized(base, width as f32, height as f32));
        Ok(match item {
            DisplayItem::Graph(i) => chart(&i.base, i.chart.width, i.chart.height),
            DisplayItem::Bar(i) => chart(&i.base, i.chart.width, i.chart.height),
            DisplayItem::Donut(i) => chart(&i.base, i.chart.width, i.chart.height),
            DisplayItem::Shape(i) => chart(&i.base, i.width, i.height),
            DisplayItem::Guide(i) => {
                let half = i.length as f32 / 2.0;
                let (x, y) = (i.base.x as f32, i.base.y as f32);
                Some(Rect::new(x - half, y - 5.0, x + half, y + 5.0))
            }
            // Only for the union of an outer group.
            DisplayItem::Group(_) => Some(Rect::new(0.0, 0.0, 0.0, 0.0)),
            DisplayItem::Image(i) => {
                let origin = self.origin(&i.image);
                Some(self.image_bounds(&i.base, &i.image, origin))
            }
            DisplayItem::SensorImage(i) => {
                let origin = self.origin(&i.image);
                Some(self.image_bounds(&i.base, &i.image, origin))
            }
            DisplayItem::HttpImage(i) => {
                let origin = self.http_origin(i);
                Some(self.image_bounds(&i.base, &i.image, origin))
            }
            DisplayItem::Gauge(i) => Some(self.gauge_bounds(i)),
            DisplayItem::TableSensor(i) => Some(self.table_bounds(item, i)?),
            DisplayItem::Text(i) => Some(self.text_bounds(item, &i.base, &i.style)?),
            DisplayItem::Sensor(i) => Some(self.text_bounds(item, &i.base, &i.style)?),
            DisplayItem::Clock(i) => Some(self.text_bounds(item, &i.base, &i.style)?),
            DisplayItem::Calendar(i) => Some(self.text_bounds(item, &i.base, &i.style)?),
            DisplayItem::Opaque(_) => None,
        })
    }

    /// `MeasureString` with the size of the element, not that of the frame.
    fn measured(&mut self, text: &str, style: &TextStyle) -> Result<(f32, f32), RenderError> {
        let asked = TextRequest {
            right_align: false,
            center_align: false,
            ..request(style, 1.0)
        };
        self.fonts.measure(text, &asked, self.font_scale)
    }

    fn text_bounds(
        &mut self,
        item: &DisplayItem,
        base: &ItemBase,
        style: &TextStyle,
    ) -> Result<Rect, RenderError> {
        let text = match text_content(item, &self.context.text) {
            Some(TextContent::Text { text, .. }) => text,
            _ => String::new(),
        };
        let (width, height) = self.measured(&text, style)?;
        let mut rect = placed(base, style, width, height);
        if style.glow_enabled && style.glow_radius > 0 {
            let radius = style.glow_radius as f32;
            rect = rect.with_outset((radius, radius));
        }
        Ok(rect)
    }

    /// As high as all the rows the table may have, whatever it has; no glow.
    fn table_bounds(
        &mut self,
        item: &DisplayItem,
        table: &TableSensorItem,
    ) -> Result<Rect, RenderError> {
        let (base, style) = (&table.base, &table.style);
        match text_content(item, &self.context.text) {
            Some(TextContent::Table(TableContent { columns, .. })) => {
                let (_, line) = self.measured("A", style)?;
                let lines = table.max_rows.saturating_add(i32::from(table.show_header));
                let width: f32 = columns.iter().map(|c| c.width as f32 + 10.0).sum();
                Ok(sized(base, width, line * lines as f32))
            }
            Some(TextContent::Text { text, .. }) => {
                let (width, height) = self.measured(&text, style)?;
                Ok(placed(base, style, width, height))
            }
            None => Ok(sized(base, 0.0, 0.0)),
        }
    }

    /// The size of the picture as far as it is known: asking for the bounds loads none.
    fn natural(&mut self, image: &ImageProperties, origin: Origin) -> (i32, i32) {
        if image.width != 0 && image.height != 0 {
            return (0, 0);
        }
        match origin {
            Origin::Path(key) | Origin::Asset(key) => {
                let asset = self.images.store.asset(&key);
                let size = asset.map(|asset| asset.size());
                size.unwrap_or_else(|| self.images.videos.size(&key))
            }
            Origin::Nothing | Origin::Refused { .. } => (0, 0),
            plugin @ Origin::Plugin { .. } => {
                let wanted = crate::image::Wanted::default();
                let found = self.find(plugin, wanted).ok().flatten();
                found.map_or((0, 0), |found| found.size())
            }
        }
    }

    fn extent(&mut self, image: &ImageProperties, origin: Origin, percent: i32) -> (f32, f32) {
        let natural = self.natural(image, origin);
        let side = |set: i32, natural: i32| {
            let size = if set != 0 { set } else { natural };
            size as f32 * (percent as f32 / 100.0)
        };
        (side(image.width, natural.0), side(image.height, natural.1))
    }

    /// A picture without a size is a point, which the union of a group counts.
    fn image_bounds(&mut self, base: &ItemBase, image: &ImageProperties, origin: Origin) -> Rect {
        let (width, height) = self.extent(image, origin, image.scale);
        sized(base, width, height)
    }

    /// Whether a selected item gets its mark: the image branch of `PanelDraw` returns
    /// before it for a picture that would be drawn with no size. A picture out of range
    /// only breaks out of the branch, so it gets one whatever its size.
    pub(super) fn marked(&self, item: &DisplayItem, rect: Rect) -> bool {
        use DisplayItem::{HttpImage, Image, SensorImage};
        let drawn = |side: f32| position(side as i32, self.context.scale) > 0;
        match item {
            SensorImage(i) if !sensor_image_visible(i, self.context.text.snapshot) => true,
            Image(_) | SensorImage(_) | HttpImage(_) => drawn(rect.width()) && drawn(rect.height()),
            _ => true,
        }
    }

    /// With both sides set, those, without the scale; else the current image.
    fn gauge_bounds(&mut self, item: &GaugeItem) -> Rect {
        if item.width != 0 && item.height != 0 {
            return sized(&item.base, item.width as f32, item.height as f32);
        }
        let images = item.images.iter().filter_map(|image| match image {
            GaugeImage::Image(image) => Some(image),
            GaugeImage::Opaque(_) => None,
        });
        let images: Vec<_> = images.collect();
        let state = self.images.gauges.get(&item.base.id);
        let current = state.map_or(0, |state| state.current());
        let at = current.min(images.len().saturating_sub(1));
        let Some(image) = images.get(at) else {
            return sized(&item.base, 0.0, 0.0);
        };
        let origin = self.origin(&image.image);
        let (width, height) = self.extent(&image.image, origin, item.scale);
        sized(&item.base, width, height)
    }
}
