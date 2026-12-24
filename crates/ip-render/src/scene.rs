//! The rules common to every element: visibility, order, groups and failures.

use std::path::PathBuf;
use std::time::Duration;

use ip_eval::{TextContent, TextContext, text_content};
use ip_model::DisplayItem;
use ip_sensors::History;
use skia_safe::Canvas;

use crate::chart::ChartMemory;
use crate::decorate::{Decorations, Marks};
use crate::image::ImageState;
use crate::shape::ShapeClocks;
use crate::{FontLibrary, RenderError};

/// What a frame reads besides the profile.
#[derive(Debug, Clone, Copy)]
pub struct FrameContext<'a> {
    /// Readings, language and local time.
    pub text: TextContext<'a>,
    /// The universal time in milliseconds, which scrolling text follows: every consumer
    /// shows the same position.
    pub utc_millis: i64,
    /// 1 for the frame at its size, less for a preview, which is that much smaller.
    pub scale: f32,
    /// What graphs, bars and donuts read besides the readings.
    pub charts: ChartClock<'a>,
}

/// The samples of the charts and the pace of their animations.
#[derive(Debug, Clone, Copy)]
pub struct ChartClock<'a> {
    /// The samples. A frame with a chart adds one to every series when it is due, so
    /// all consumers share one history.
    pub history: &'a History,
    /// Time from any fixed, monotonic origin, also the clock of animated images,
    /// gauges and the image cache.
    pub now: Duration,
    /// The `TargetFrameRate` setting, which sets the pace of the animations.
    pub frame_rate: i32,
    /// A still picture: values are shown at once.
    pub preview: bool,
}

/// An element that was left out of the frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemFailure {
    /// The name of the element.
    pub name: String,
    /// Why it was left out.
    pub error: RenderError,
}

/// The state of the drawing of one frame.
pub(crate) struct Painter<'a, 'c> {
    pub(crate) canvas: &'a Canvas,
    pub(crate) fonts: &'a mut FontLibrary,
    pub(crate) context: &'a FrameContext<'c>,
    pub(crate) font_scale: f32,
    pub(crate) charts: &'a mut ChartMemory,
    pub(crate) images: &'a mut ImageState,
    /// The folder of the assets of the profile.
    pub(crate) assets: Option<PathBuf>,
    pub(crate) failures: Vec<ItemFailure>,
    pub(crate) shapes: &'a mut ShapeClocks,
    pub(crate) decorations: &'a Decorations<'a>,
    pub(crate) marks: Marks,
}

impl Painter<'_, '_> {
    /// Draws the visible items in order. A failure leaves out its item only, and no
    /// item can leave the canvas turned or clipped for the next.
    pub(crate) fn items(&mut self, items: &[DisplayItem]) {
        for item in items {
            if item.base().is_some_and(|base| base.hidden) {
                continue;
            }
            let saved = self.canvas.save();
            if let Err(error) = self.item(item).and_then(|()| self.note(item)) {
                let name = item.base().map(|base| base.name.clone());
                let name = name.unwrap_or_default();
                self.failures.push(ItemFailure { name, error });
            }
            self.canvas.restore_to_count(saved);
        }
    }

    fn item(&mut self, item: &DisplayItem) -> Result<(), RenderError> {
        match item {
            // The place and the rotation of a group do not move its items.
            DisplayItem::Group(group) => {
                self.items(&group.items);
                Ok(())
            }
            DisplayItem::Text(text) => self.text_family(item, &text.base, &text.style),
            DisplayItem::Sensor(text) => self.text_family(item, &text.base, &text.style),
            DisplayItem::Clock(text) => self.text_family(item, &text.base, &text.style),
            DisplayItem::Calendar(text) => self.text_family(item, &text.base, &text.style),
            DisplayItem::TableSensor(text) => self.text_family(item, &text.base, &text.style),
            DisplayItem::Graph(graph) => self.graph(graph),
            DisplayItem::Bar(bar) => self.bar(bar),
            DisplayItem::Donut(donut) => self.donut(donut),
            DisplayItem::Image(image) => self.image(&image.base, &image.image),
            DisplayItem::HttpImage(image) => self.http_image(image),
            DisplayItem::SensorImage(image) => self.sensor_image(image),
            DisplayItem::Gauge(gauge) => self.gauge(gauge),
            DisplayItem::Shape(shape) => {
                self.shape(shape);
                Ok(())
            }
            DisplayItem::Guide(guide) => {
                self.guide(guide);
                Ok(())
            }
            DisplayItem::Opaque(_) => Err(RenderError::NotDrawnYet("unknown")),
        }
    }

    fn text_family(
        &mut self,
        item: &DisplayItem,
        base: &ip_model::ItemBase,
        style: &ip_model::TextStyle,
    ) -> Result<(), RenderError> {
        match text_content(item, &self.context.text) {
            Some(TextContent::Text { text, color }) => self.text(base, style, &text, &color),
            Some(TextContent::Table(table)) => self.table(base, style, &table),
            None => Ok(()),
        }
    }
}
