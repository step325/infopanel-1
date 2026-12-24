//! `CreateGradient` of `SkiaGraphics`: the six ways three colors run over a path.

use std::f32::consts::PI;

use ip_model::GradientType;
use skia_safe::gradient::{Colors, Gradient, Interpolation, shaders};
use skia_safe::{BlendMode, Color, Color4f, Matrix, Point, Rect, Shader, TileMode};

/// The three colors of a shape: that of the fill or frame, then the two of the gradient.
pub(super) type Stops = [Color; 3];

/// The bounds of the turned path, and the angle.
struct Spread {
    centre: Point,
    half_diagonal: f32,
    longest: f32,
    angle: f32,
}

impl Spread {
    /// The two ends of a line through the centre at `radians`.
    fn line(&self, radians: f32) -> (Point, Point) {
        let dx = radians.cos() * self.half_diagonal;
        let dy = radians.sin() * self.half_diagonal;
        let Point { x, y } = self.centre;
        (Point::new(x - dx, y - dy), Point::new(x + dx, y + dy))
    }

    fn turn(&self, degrees: f32) -> Matrix {
        Matrix::rotate_deg_pivot(degrees, self.centre)
    }

    fn radians(&self) -> f32 {
        self.angle * (PI / 180.0)
    }
}

fn floats(colors: &[Color]) -> Vec<Color4f> {
    colors.iter().copied().map(Color4f::from).collect()
}

fn linear(ends: (Point, Point), colors: &[Color], places: &[f32]) -> Option<Shader> {
    let colors = floats(colors);
    let colors = Colors::new(&colors, Some(places), TileMode::Clamp, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    shaders::linear_gradient(ends, &gradient, None)
}

fn sweep(centre: Point, colors: &[Color], places: &[f32]) -> Option<Shader> {
    let colors = floats(colors);
    let colors = Colors::new(&colors, Some(places), TileMode::Clamp, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    shaders::sweep_gradient(centre, (0.0, 360.0), &gradient, None)
}

/// Grows and shrinks with the sine of the angle.
fn radial(spread: &Spread, [a, b, c]: Stops) -> Option<Shader> {
    let pulse = (spread.radians().sin() + 1.0) / 2.0;
    let radius = spread.longest * (0.8 + 0.5 * pulse);
    let first = (0.3 * pulse * 1.2).min(1.0);
    let second = (0.6 * pulse * 1.1).min(1.0);
    let colors = floats(&[a, b, c, c]);
    let places = [0.0, first, second, 1.0];
    let colors = Colors::new(&colors, Some(&places), TileMode::Clamp, None);
    let gradient = Gradient::new(colors, Interpolation::default());
    shaders::radial_gradient((spread.centre, radius), &gradient, None)
}

/// Two lines at right angles, multiplied.
fn diamond(spread: &Spread, [a, b, c]: Stops) -> Option<Shader> {
    let colors = [c, b, a, b, c];
    let places = [0.0, 0.25, 0.5, 0.75, 1.0];
    let radians = spread.radians();
    let first = linear(spread.line(radians), &colors, &places)?;
    let second = linear(spread.line(radians + PI / 2.0), &colors, &places)?;
    Some(skia_safe::shaders::blend(
        BlendMode::Multiply,
        first,
        second,
    ))
}

fn spiral(spread: &Spread, stops: Stops) -> Option<Shader> {
    let colors: Vec<Color> = stops.into_iter().cycle().take(10).collect();
    let places: Vec<f32> = (0..10).map(|step| step as f32 / 9.0).collect();
    let shader = sweep(spread.centre, &colors, &places)?;
    Some(shader.with_local_matrix(&spread.turn(spread.angle)))
}

/// The shader of a path with these bounds; `None` for a kind nobody knows, and the
/// shape then has its first color.
pub(super) fn shader(
    kind: &GradientType,
    bounds: Rect,
    stops: Stops,
    angle: i32,
) -> Option<Shader> {
    let (width, height) = (bounds.width(), bounds.height());
    let spread = Spread {
        centre: Point::new(bounds.center_x(), bounds.center_y()),
        half_diagonal: (width * width + height * height).sqrt() / 2.0,
        longest: width.max(height),
        angle: angle as f32,
    };
    let [a, b, c] = stops;
    match kind {
        // Turned the other way from the two lines below: 0 runs from the top down.
        GradientType::Linear => {
            let radians = (90.0 - spread.angle) * (PI / 180.0);
            linear(spread.line(radians), &stops, &[0.0, 0.5, 1.0])
        }
        GradientType::Sweep => {
            let places = [0.0, 0.33, 0.67, 1.0];
            let shader = sweep(spread.centre, &[a, b, c, a], &places)?;
            Some(shader.with_local_matrix(&spread.turn(spread.angle - 90.0)))
        }
        GradientType::Radial => radial(&spread, stops),
        GradientType::Diamond => diamond(&spread, stops),
        GradientType::Reflected => {
            let places = [0.0, 0.25, 0.5, 0.75, 1.0];
            linear(spread.line(spread.radians()), &[a, b, c, b, a], &places)
        }
        GradientType::Spiral => spiral(&spread, stops),
        GradientType::Unknown(_) => None,
    }
}
