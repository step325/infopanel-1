//! The line graph and the histogram. The oldest sample is at the right and the newest at
//! the left, as in the C#.

use ip_eval::{GraphPoint, GraphValues, Level};
use ip_model::{ChartProperties, GraphItem, GraphType};
use skia_safe::{Canvas, Path, PathBuilder, Point, Rect};

use crate::RenderError;
use crate::color::color;
use crate::paint::{fill, frame, frame_box, stroke};

/// Where each sample is: `step` pixels from the previous, leftwards from the right edge.
fn line_points(item: &GraphItem, samples: &[GraphPoint]) -> Vec<Point> {
    let (width, height) = (item.chart.width, item.chart.height);
    let half = f64::from(item.thickness) / 2.0;
    let point = |(index, sample): (usize, &GraphPoint)| {
        let back = i32::try_from(index).unwrap_or(i32::MAX);
        let x = width.saturating_sub(back.saturating_mul(item.step));
        // `(int)` cuts towards zero.
        let y = (f64::from(height) - (sample.height + half)) as i32;
        Point::new(x as f32, y as f32)
    };
    samples.iter().enumerate().map(point).collect()
}

/// The first and last point of every stretch of one level. The segment from a point to
/// the next has the level of the first of the two.
fn runs(samples: &[GraphPoint]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start = 0;
    while start + 1 < samples.len() {
        let mut end = start + 1;
        while end + 1 < samples.len() && samples[end].level == samples[start].level {
            end += 1;
        }
        runs.push((start, end));
        start = end;
    }
    runs
}

fn line_color(chart: &ChartProperties, level: Level) -> &str {
    match level {
        Level::Base => &chart.color,
        Level::First => &chart.threshold_color,
        Level::Second => &chart.threshold2_color,
    }
}

/// Under the line the thresholds use their own color, alpha included.
fn area_color(item: &GraphItem, level: Level) -> &str {
    match level {
        Level::Base => &item.fill_color,
        level => line_color(&item.chart, level),
    }
}

fn through(start: Point, points: &[Point]) -> PathBuilder {
    let mut builder = PathBuilder::new();
    builder.move_to(start);
    for point in points {
        builder.line_to(*point);
    }
    builder
}

/// Without thresholds: one path from below the right edge, through the points, down
/// again; filled, then outlined whole, so the way down shows.
fn one_line(canvas: &Canvas, item: &GraphItem, points: &[Point]) -> Result<(), RenderError> {
    let Some(last) = points.last() else {
        return Ok(());
    };
    let thickness = item.thickness;
    let right = item.chart.width.saturating_add(thickness) as f32;
    let below = item.chart.height.saturating_add(thickness) as f32;
    let mut builder = through(Point::new(right, below), points);
    builder.line_to((last.x - thickness as f32, below));
    let path = builder.detach();
    if item.fill {
        canvas.draw_path(&path, &fill(color(&item.fill_color)?));
    }
    let line = color(&item.chart.color)?;
    canvas.draw_path(&path, &stroke(line, thickness as f32));
    Ok(())
}

/// The area of a run, closed on the base below the box.
fn area(points: &[Point], below: f32) -> Option<Path> {
    let (first, last) = (points.first()?, points.last()?);
    let mut builder = through(*first, &points[1..]);
    builder.line_to((last.x, below));
    builder.line_to((first.x, below));
    builder.close();
    Some(builder.detach())
}

fn by_level(
    canvas: &Canvas,
    item: &GraphItem,
    samples: &[GraphPoint],
    points: &[Point],
) -> Result<(), RenderError> {
    let below = item.chart.height.saturating_add(item.thickness) as f32;
    for (start, end) in runs(samples) {
        let level = samples[start].level;
        let stretch = &points[start..=end];
        if let Some(under) = area(stretch, below).filter(|_| item.fill) {
            canvas.draw_path(&under, &fill(color(area_color(item, level))?));
        }
        let line = through(stretch[0], &stretch[1..]).detach();
        let paint = stroke(
            color(line_color(&item.chart, level))?,
            item.thickness as f32,
        );
        canvas.draw_path(&line, &paint);
    }
    Ok(())
}

/// The box of a column, one pixel above the bottom.
fn column(item: &GraphItem, index: usize, height: f64) -> Rect {
    let thickness = item.thickness;
    let pitch = thickness.saturating_add(item.step.max(1)).saturating_add(2);
    let back = i32::try_from(index).unwrap_or(i32::MAX);
    let right_most = item.chart.width.saturating_sub(thickness).saturating_sub(2);
    let left = right_most.saturating_sub(back.saturating_mul(pitch));
    let height = height as i32;
    let top = item.chart.height.saturating_sub(height).saturating_sub(1);
    Rect::from_xywh(left as f32, top as f32, thickness as f32, height as f32)
}

fn histogram(canvas: &Canvas, item: &GraphItem, samples: &[GraphPoint]) -> Result<(), RenderError> {
    for (index, sample) in samples.iter().enumerate() {
        let bar = column(item, index, sample.height);
        if item.fill {
            canvas.draw_rect(bar, &fill(color(&item.fill_color)?));
        }
        let outline = color(line_color(&item.chart, sample.level))?;
        canvas.draw_rect(bar, &stroke(outline, 1.0));
    }
    Ok(())
}

pub(super) fn draw(
    canvas: &Canvas,
    item: &GraphItem,
    values: &GraphValues,
) -> Result<(), RenderError> {
    let chart = &item.chart;
    if chart.background {
        let whole = Rect::from_wh(chart.width as f32, chart.height as f32);
        canvas.draw_rect(whole, &fill(color(&chart.background_color)?));
    }
    let samples = &values.points;
    match item.graph_type {
        GraphType::Line => {
            let points = line_points(item, samples);
            if values.by_level {
                by_level(canvas, item, samples, &points)?;
            } else {
                one_line(canvas, item, &points)?;
            }
        }
        GraphType::Histogram => histogram(canvas, item, samples)?,
        _ => {}
    }
    if chart.frame {
        let around = Path::rect(frame_box(chart.width, chart.height), None);
        frame(canvas, &around, &chart.frame_color);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
