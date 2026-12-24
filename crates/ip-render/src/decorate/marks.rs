//! The grid, the blinking rectangles of the selected items and the rectangle of the group
//! a drag is over (`PanelDraw.Run` and `RectToPath`).

use ip_model::{DisplayItem, ItemId, Profile};
use skia_safe::{Canvas, Matrix, Path, PathOp, Point, Rect};

use super::{Grid, Selection};
use crate::RenderError;
use crate::color::color;
use crate::paint::{optional, stroke};
use crate::scene::{ItemFailure, Painter};

/// Visible for 600 ms of every second.
const ON_MILLIS: u128 = 600;
const CYCLE_MILLIS: u128 = 1000;
const HOVER: &str = "#FFFFA500";
/// A spacing near 0 would otherwise draw for ever.
const MOST_LINES: u32 = 10_000;

/// The rectangles of the selected items drawn so far, each with its rotation.
pub(crate) type Marks = Vec<(Rect, i32)>;

/// The outline of a rectangle turned around its centre and cut to the canvas; `None`
/// when nothing of it is inside.
fn outline(rect: Rect, rotation: i32, size: (f32, f32), pen: f32) -> Option<Path> {
    let half = pen / 2.0;
    let inside = Rect::new(half, half, size.0 - half, size.1 - half);
    let meets = rect.left < inside.right
        && rect.right > inside.left
        && rect.top < inside.bottom
        && rect.bottom > inside.top;
    if !meets && rotation == 0 {
        return None;
    }
    let mut path = Path::rect(rect, None);
    if rotation != 0 {
        let centre = Point::new(rect.center_x(), rect.center_y());
        path = path.make_transform(&Matrix::rotate_deg_pivot(rotation as f32, centre));
    }
    let around = *path.bounds();
    let outside = around.right < half
        || around.left > size.0 - half
        || around.bottom < half
        || around.top > size.1 - half;
    if outside {
        return None;
    }
    let whole = around.left >= half
        && around.top >= half
        && around.right <= size.0 - half
        && around.bottom <= size.1 - half;
    if whole {
        return Some(path);
    }
    path.op(&Path::rect(inside, None), PathOp::Intersect)
}

fn mark(canvas: &Canvas, rect: Rect, rotation: i32, profile: &Profile, pen: f32, paint: &str) {
    let size = (profile.width as f32, profile.height as f32);
    if let (Some(path), Some(color)) = (outline(rect, rotation, size, pen), optional(paint)) {
        canvas.draw_path(&path, &stroke(color, pen));
    }
}

fn grid(canvas: &Canvas, profile: &Profile, grid: Grid<'_>) -> Result<(), RenderError> {
    let spacing = grid.spacing;
    if spacing.is_nan() || spacing <= 0.0 {
        return Ok(());
    }
    let paint = stroke(color(grid.color)?, 1.0);
    let (width, height) = (profile.width as f32, profile.height as f32);
    let places = |side: f32| {
        let lines = (1..MOST_LINES).take_while(move |&line| (line as f32) < side / spacing);
        lines.map(move |line| line as f32 * spacing + 0.5)
    };
    for x in places(width) {
        canvas.draw_line((x, 0.0), (x, height), &paint);
    }
    for y in places(height) {
        canvas.draw_line((0.0, y), (width, y), &paint);
    }
    Ok(())
}

/// The item of this identity, wherever it is in the groups.
fn find(items: &[DisplayItem], id: ItemId) -> Option<&DisplayItem> {
    items.iter().find_map(|item| match item {
        _ if item.base().is_some_and(|base| base.id == id) => Some(item),
        DisplayItem::Group(group) => find(&group.items, id),
        _ => None,
    })
}

impl Painter<'_, '_> {
    /// Keeps the rectangle of an item that is selected, after it has been drawn.
    pub(crate) fn note(&mut self, item: &DisplayItem) -> Result<(), RenderError> {
        let Some(base) = item.base() else {
            return Ok(());
        };
        let selected = self
            .decorations
            .selection
            .is_some_and(|selection| selection.items.contains(&base.id));
        if !selected || matches!(item, DisplayItem::Group(_)) {
            return Ok(());
        }
        if let Some(rect) = self.bounds(item)?.filter(|&rect| self.marked(item, rect)) {
            self.marks.push((rect, base.rotation));
        }
        Ok(())
    }

    /// Draws over the items what the caller asked for.
    pub(crate) fn decorate(&mut self, profile: &Profile, items: &[DisplayItem]) {
        let shown = self
            .decorations
            .selection
            .filter(|_| !self.marks.is_empty());
        if let Some(selection) = shown {
            self.selection(profile, selection);
        }
        self.hovered(profile, items);
        let fps = self.decorations.fps.filter(|_| profile.show_fps);
        if let Some(Err(error)) = fps.map(|fps| self.fps_band(profile, fps)) {
            let name = "FPS".to_owned();
            self.failures.push(ItemFailure { name, error });
        }
    }

    /// The rectangle around what the group an item is dragged over holds.
    fn hovered(&mut self, profile: &Profile, items: &[DisplayItem]) {
        let hovered = self.decorations.hover_group;
        let Some(DisplayItem::Group(group)) = hovered.and_then(|id| find(items, id)) else {
            return;
        };
        // `SKRect.Union`, which counts empty rectangles too, so that a group inside the
        // group stretches it to the corner of the profile.
        let mut union: Option<Rect> = None;
        for item in &group.items {
            if item.base().is_some_and(|base| base.hidden) {
                continue;
            }
            let Ok(Some(rect)) = self.bounds(item) else {
                continue;
            };
            union = Some(union.map_or(rect, |all| {
                let (left, top) = (all.left.min(rect.left), all.top.min(rect.top));
                let right = all.right.max(rect.right);
                Rect::new(left, top, right, all.bottom.max(rect.bottom))
            }));
        }
        if let Some(rect) = union {
            mark(self.canvas, rect, 0, profile, 3.0, HOVER);
        }
    }

    fn selection(&mut self, profile: &Profile, selection: Selection<'_>) {
        if let Some(Err(error)) = selection.grid.map(|g| grid(self.canvas, profile, g)) {
            let name = "grid".to_owned();
            self.failures.push(ItemFailure { name, error });
        }
        if self.context.charts.now.as_millis() % CYCLE_MILLIS < ON_MILLIS {
            for &(rect, rotation) in &self.marks {
                mark(self.canvas, rect, rotation, profile, 2.0, selection.color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use skia_safe::Rect;

    use super::outline;

    const SIZE: (f32, f32) = (100.0, 50.0);

    #[test]
    fn a_rectangle_is_kept_cut_or_left_out_as_it_meets_the_canvas() {
        let inside = Rect::new(10.0, 10.0, 20.0, 20.0);
        assert_eq!(*outline(inside, 0, SIZE, 2.0).unwrap().bounds(), inside);
        let across = Rect::new(-10.0, 10.0, 20.0, 80.0);
        let cut = *outline(across, 0, SIZE, 2.0).unwrap().bounds();
        assert_eq!(cut, Rect::new(1.0, 10.0, 20.0, 49.0));
        let far = Rect::new(200.0, 10.0, 220.0, 20.0);
        assert!(outline(far, 0, SIZE, 2.0).is_none());
        // Turned, it may reach the canvas: it is judged after the turn.
        let beside = Rect::new(-20.0, 0.0, 0.0, 40.0);
        assert!(outline(beside, 0, SIZE, 2.0).is_none());
        assert!(outline(beside, 45, SIZE, 2.0).is_some());
    }
}
