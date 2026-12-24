//! The sizes of the items of the oracle, and lists with rotated items.

use ip_editor::{Bounds, EditSession, Point, base_mut};
use ip_model::DisplayItem;

use super::build::{items, profile};

/// What `EvaluateBounds` gives in the C# program for shapes and guides; the other items
/// of the tests cover nothing.
pub fn measure(item: &DisplayItem) -> Option<Bounds> {
    let base = item.base()?;
    let (x, y) = (base.x as f32, base.y as f32);
    match item {
        DisplayItem::Shape(shape) => Some(Bounds::new(
            x,
            y,
            x + shape.width as f32,
            y + shape.height as f32,
        )),
        DisplayItem::Guide(guide) => {
            let half = guide.length as f32 / 2.0;
            Some(Bounds::new(x - half, y - 5.0, x + half, y + 5.0))
        }
        _ => None,
    }
}

fn turn(list: &mut [DisplayItem], name: &str, degrees: i32) {
    for item in list {
        if let DisplayItem::Group(group) = item {
            turn(&mut group.items, name, degrees);
        }
        let base = base_mut(item).unwrap();
        if base.name == name {
            base.rotation = degrees;
        }
    }
}

/// A session over a short form with some items rotated, as `name:degrees;...`.
pub fn turned(text: &str, turns: &str) -> EditSession {
    let mut list = items(text);
    for one in turns.split(';').filter(|one| !one.is_empty()) {
        let (name, degrees) = one.split_once(':').unwrap();
        turn(&mut list.items, name, degrees.parse().unwrap());
    }
    EditSession::new(profile(), list)
}

/// A point from two columns of a table.
pub fn point(x: &str, y: &str) -> Point {
    Point::new(x.parse().unwrap(), y.parse().unwrap())
}
