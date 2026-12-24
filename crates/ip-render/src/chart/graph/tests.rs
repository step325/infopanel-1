//! Points, runs and columns, worked out from `GraphDraw.cs`: deduced, and drawn against
//! the oracle in `tests/charts.rs`.

use ip_eval::{GraphPoint, Level};
use ip_model::GraphItem;
use skia_safe::{Point, Rect};

use super::{area_color, column, line_color, line_points, runs};

fn item() -> GraphItem {
    let mut item = GraphItem::default();
    (item.chart.width, item.chart.height) = (100, 50);
    (item.thickness, item.step) = (3, 4);
    item
}

fn sample(height: f64, level: Level) -> GraphPoint {
    GraphPoint { height, level }
}

#[test]
fn points_go_leftwards_and_their_height_is_cut_to_a_whole_pixel() {
    let samples = [sample(0.0, Level::Base), sample(47.0, Level::Base)];
    let points = line_points(&item(), &samples);
    // 50 - 1.5 = 48.5 and 50 - 48.5 = 1.5.
    assert_eq!(points, [Point::new(100.0, 48.0), Point::new(96.0, 1.0)]);
}

#[test]
fn a_run_ends_on_the_first_point_of_another_level() {
    use Level::{Base, First, Second};
    let samples = [Base, Base, First, First, Second, Base].map(|level| sample(0.0, level));
    assert_eq!(runs(&samples), [(0, 2), (2, 4), (4, 5)]);
    assert!(runs(&samples[..1]).is_empty());
}

#[test]
fn a_threshold_colors_the_line_and_the_area_with_its_own_color() {
    let item = item();
    assert_eq!(line_color(&item.chart, Level::Base), "#808080");
    assert_eq!(area_color(&item, Level::Base), "#3C888DFF");
    assert_eq!(area_color(&item, Level::First), "#DD8800");
    assert_eq!(line_color(&item.chart, Level::Second), "#FF0000");
    assert_eq!(area_color(&item, Level::Second), "#FF0000");
}

#[test]
fn columns_leave_their_thickness_their_step_and_two_pixels() {
    assert_eq!(
        column(&item(), 0, 10.0),
        Rect::from_xywh(95.0, 39.0, 3.0, 10.0)
    );
    assert_eq!(
        column(&item(), 2, 0.0),
        Rect::from_xywh(77.0, 49.0, 3.0, 0.0)
    );
}
