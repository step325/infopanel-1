//! The bar: background, fill from the left or from the bottom, frame.

use ip_eval::BarValue;
use ip_model::BarItem;
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{Canvas, Color, Color4f, Path, PathBuilder, RRect, Rect, TileMode};

use super::paint::{fill, frame, frame_box, optional};

/// The room inside the frame and the radius of its corners.
fn inner(item: &BarItem) -> (Rect, f32) {
    let (width, height) = (item.chart.width as f32, item.chart.height as f32);
    let radius = item.corner_radius as f32;
    if !item.chart.frame {
        return (Rect::new(0.0, 0.0, width, height), radius);
    }
    // One pixel in on every side, so that the frame does not blend with the fill.
    let (left, top) = (width.min(1.0), height.min(1.0));
    let right = (width - 1.0).max(left);
    let bottom = (height - 1.0).max(top);
    (Rect::new(left, top, right, bottom), (radius - 1.0).max(0.0))
}

/// The filled part: from the bottom when the bar is taller than wide, else from the left.
fn filled(item: &BarItem, room: Rect, length: f64) -> Rect {
    let length = length as f32;
    if item.chart.height > item.chart.width {
        let top = room.bottom - length.min(room.height());
        return Rect::new(room.left, top, room.right, room.bottom);
    }
    let right = room.left + length.min(room.width());
    Rect::new(room.left, room.top, right, room.bottom)
}

fn rounded(rect: Rect, radius: f32) -> Path {
    let mut builder = PathBuilder::new();
    builder.add_rrect(RRect::new_rect_xy(rect, radius, radius), None, None);
    builder.detach()
}

/// From the color to the other: always across, over the filled part only, with its ends
/// half a diagonal from the middle, so the other color is never reached in full.
fn blend(canvas: &Canvas, path: &Path, color: Color, other: Color) {
    let bounds = *path.bounds();
    let (width, height) = (bounds.width(), bounds.height());
    let half = (width * width + height * height).sqrt() / 2.0;
    let (x, y) = (bounds.center_x(), bounds.center_y());
    let colors = [color, color, other].map(Color4f::from);
    let places = [0.0, 0.5, 1.0];
    let colors = Colors::new(&colors, Some(&places), TileMode::Clamp, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    // The paint keeps the color: its alpha counts twice, as in the C#.
    let mut paint = fill(color);
    let ends = ((x - half, y), (x + half, y));
    paint.set_shader(shaders::linear_gradient(ends, &gradient, None));
    canvas.draw_path(path, &paint);
}

pub(super) fn draw(canvas: &Canvas, item: &BarItem, value: BarValue<'_>) {
    let chart = &item.chart;
    let (room, radius) = inner(item);
    if let Some(background) = optional(&chart.background_color).filter(|_| chart.background) {
        canvas.draw_path(&rounded(room, radius), &fill(background));
    }
    if let Some(color) = optional(value.color).filter(|_| value.length > 0.0) {
        let path = rounded(filled(item, room, value.length), radius);
        match optional(&item.gradient_color).filter(|_| item.gradient) {
            Some(other) => blend(canvas, &path, color, other),
            None => {
                canvas.draw_path(&path, &fill(color));
            }
        }
    }
    if chart.frame {
        let radius = (item.corner_radius as f32 - 0.5).max(0.0);
        let around = rounded(frame_box(chart.width, chart.height), radius);
        frame(canvas, &around, &chart.frame_color);
    }
}

#[cfg(test)]
mod tests {
    use ip_model::BarItem;
    use skia_safe::Rect;

    use super::{filled, inner};

    fn item(width: i32, height: i32) -> BarItem {
        let mut item = BarItem::default();
        (item.chart.width, item.chart.height) = (width, height);
        item.corner_radius = 6;
        item
    }

    #[test]
    fn a_frame_takes_a_pixel_on_every_side_and_one_of_radius_deduced() {
        let mut bar = item(100, 20);
        assert_eq!(inner(&bar), (Rect::new(1.0, 1.0, 99.0, 19.0), 5.0));
        bar.chart.frame = false;
        assert_eq!(inner(&bar), (Rect::new(0.0, 0.0, 100.0, 20.0), 6.0));
        assert_eq!(inner(&item(1, 1)).0, Rect::new(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn a_tall_bar_fills_from_the_bottom_and_stops_at_its_room_deduced() {
        let (wide, tall) = (item(100, 20), item(20, 100));
        let room = inner(&wide).0;
        assert_eq!(filled(&wide, room, 30.0), Rect::new(1.0, 1.0, 31.0, 19.0));
        assert_eq!(filled(&wide, room, 100.0), room);
        let room = inner(&tall).0;
        assert_eq!(filled(&tall, room, 30.0), Rect::new(1.0, 69.0, 19.0, 99.0));
    }
}
