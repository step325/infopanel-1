//! Graphs, bars and donuts (`GraphDraw.cs`): each is drawn on a bitmap of its own size,
//! which `PanelDraw` then copies on the frame, scaled, mirrored and turned. What leaves
//! the bitmap is cut.
//!
//! The scale, the heights and the animated values come from [`ip_eval`], the samples
//! from [`ip_sensors::History`]. The C# throws in places where here only the item is
//! left out; what it draws, however odd, is drawn the same.

mod bar;
mod donut;
mod graph;
mod memory;
mod paint;

use ip_eval::{ChartFrame, bar_value, donut_value, graph_values};
use ip_model::{BarItem, ChartProperties, DonutItem, GraphItem, ItemBase};
use skia_safe::{Canvas, Color, FilterMode, MipmapMode, Point, Rect, SamplingOptions};

use crate::RenderError;
use crate::placement::{center, position, rotate};
use crate::scene::Painter;
use crate::surface::Surface;

pub(crate) use memory::ChartMemory;

/// Copies the bitmap of a chart to its place.
fn copy(
    canvas: &Canvas,
    surface: &mut Surface,
    base: &ItemBase,
    chart: &ChartProperties,
    scale: f32,
) {
    let (x, y) = (position(base.x, scale), position(base.y, scale));
    let width = position(chart.width, scale);
    let height = position(chart.height, scale);
    let middle = center(x, y, width, height);
    canvas.save();
    if chart.flip_x {
        let pivot = Point::new(middle.0 as f32, middle.1 as f32);
        canvas.translate(pivot);
        canvas.scale((-1.0, 1.0));
        canvas.translate(-pivot);
    }
    rotate(canvas, base.rotation, middle);
    let target = Rect::from_xywh(x as f32, y as f32, width as f32, height as f32);
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Nearest);
    let image = surface.image();
    let paint = paint::smooth();
    canvas.draw_image_rect_with_sampling_options(image, None, target, sampling, &paint);
    canvas.restore();
}

impl<'c> Painter<'_, 'c> {
    /// What a chart reads. Sampling here, as the C# does, means that the history grows
    /// only while some chart is drawn.
    fn chart_frame(&self) -> ChartFrame<'c> {
        let clock = self.context.charts;
        let snapshot = self.context.text.snapshot;
        clock.history.sample_if_due(clock.now, snapshot);
        ChartFrame {
            snapshot,
            history: clock.history,
            now: clock.now,
            frame_rate: clock.frame_rate,
            preview: clock.preview,
        }
    }

    /// Draws on a bitmap of the size of the chart and copies it on the frame.
    fn bitmap(
        &self,
        base: &ItemBase,
        chart: &ChartProperties,
        draw: impl FnOnce(&Canvas) -> Result<(), RenderError>,
    ) -> Result<(), RenderError> {
        let mut surface = Surface::new(chart.width, chart.height)?;
        surface.canvas().clear(Color::TRANSPARENT);
        draw(surface.canvas())?;
        copy(self.canvas, &mut surface, base, chart, self.context.scale);
        Ok(())
    }

    /// A line graph or a histogram: nothing at all until there is a sample.
    pub(crate) fn graph(&mut self, item: &GraphItem) -> Result<(), RenderError> {
        let frame = self.chart_frame();
        let motion = self.charts.motion(self.profile, &self.place);
        let Some(values) = graph_values(item, &frame, motion) else {
            return Ok(());
        };
        self.bitmap(&item.base, &item.chart, |canvas| {
            graph::draw(canvas, item, &values)
        })
    }

    /// A bar, drawn also without a reading.
    pub(crate) fn bar(&mut self, item: &BarItem) -> Result<(), RenderError> {
        let frame = self.chart_frame();
        let motion = self.charts.motion(self.profile, &self.place);
        let value = bar_value(item, &frame, motion);
        self.bitmap(&item.base, &item.chart, |canvas| {
            bar::draw(canvas, item, value);
            Ok(())
        })
    }

    /// A donut: nothing at all until there is a sample.
    pub(crate) fn donut(&mut self, item: &DonutItem) -> Result<(), RenderError> {
        let frame = self.chart_frame();
        let motion = self.charts.motion(self.profile, &self.place);
        let Some(percentage) = donut_value(item, &frame, motion) else {
            return Ok(());
        };
        self.bitmap(&item.base, &item.chart, |canvas| {
            donut::draw(canvas, item, percentage)
        })
    }
}
