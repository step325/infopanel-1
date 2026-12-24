//! The rules common to every element: visibility, order, groups and failures.

use ip_eval::{TextContent, TextContext, text_content};
use ip_model::DisplayItem;
use skia_safe::Canvas;

use crate::{FontLibrary, RenderError};

/// What a frame reads besides the profile.
#[derive(Debug, Clone, Copy)]
pub struct FrameContext<'a> {
    /// Readings, language and local time.
    pub text: TextContext<'a>,
    /// The universal time in milliseconds, which scrolling text follows: every consumer
    /// shows the same position.
    pub utc_millis: i64,
    /// 1 for the frame at its size, less for a preview.
    pub scale: f32,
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
    pub(crate) failures: Vec<ItemFailure>,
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
            if let Err(error) = self.item(item) {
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
            other => Err(RenderError::NotDrawnYet(kind(other))),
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
            Some(TextContent::Table(_)) => Err(RenderError::NotDrawnYet("table")),
            None => Ok(()),
        }
    }
}

fn kind(item: &DisplayItem) -> &'static str {
    match item {
        DisplayItem::Image(_) => "image",
        DisplayItem::HttpImage(_) => "HTTP image",
        DisplayItem::SensorImage(_) => "sensor image",
        DisplayItem::Gauge(_) => "gauge",
        DisplayItem::Graph(_) => "graph",
        DisplayItem::Bar(_) => "bar",
        DisplayItem::Donut(_) => "donut",
        DisplayItem::Shape(_) => "shape",
        DisplayItem::Guide(_) => "guide",
        _ => "unknown",
    }
}
