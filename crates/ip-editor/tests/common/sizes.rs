//! Sizes of items as a drawing would give them, and pulling a handle.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use std::time::Instant;

use ip_editor::{
    Bounds, Button, EditSession, Handle, Modifiers, MoveStep, Point, Pointer, Pressed, Stage,
    Surface, base_mut,
};
use ip_model::{DisplayItem, DisplayItems, ShapeItem};

use super::{profile, select};

/// Sizes as the drawing would give them: a text with no width is 60 by 20.
pub fn measure(item: &DisplayItem) -> Option<Bounds> {
    let base = item.base()?;
    let (x, y) = (base.x as f32, base.y as f32);
    let sized = |w: i32, h: i32| Some(Bounds::new(x, y, x + w as f32, y + h as f32));
    match item {
        DisplayItem::Shape(it) => sized(it.width, it.height),
        DisplayItem::Image(it) => {
            let side = |stored: i32| {
                let own = if stored == 0 { 40 } else { stored };
                own * it.image.scale / 100
            };
            sized(side(it.image.width), side(it.image.height))
        }
        DisplayItem::Graph(it) => sized(it.chart.width, it.chart.height),
        DisplayItem::Donut(it) => sized(it.chart.width, it.chart.height),
        DisplayItem::Gauge(it) if it.width != 0 && it.height != 0 => sized(it.width, it.height),
        DisplayItem::Gauge(_) => sized(30, 30),
        DisplayItem::Text(it) => {
            let width = if it.style.width == 0 {
                60
            } else {
                it.style.width
            };
            let auto = it.style.width == 0 && it.style.right_align;
            let left = if auto { x - width as f32 } else { x };
            let glow = if it.style.glow_enabled {
                it.style.glow_radius as f32
            } else {
                0.0
            };
            Some(Bounds::new(
                left - glow,
                y - glow,
                left + width as f32 + glow,
                y + 20.0 + glow,
            ))
        }
        DisplayItem::Guide(it) => {
            let half = it.length as f32 / 2.0;
            Some(Bounds::new(x - half, y - 5.0, x + half, y + 5.0))
        }
        DisplayItem::TableSensor(_) => sized(100, 100),
        _ => None,
    }
}

pub fn stage() -> Stage<'static> {
    Stage {
        measure: &measure,
        step: MoveStep::default(),
        handle_reach: 3.0,
        now: Instant::now(),
    }
}

pub fn alone(mut item: DisplayItem, x: i32, y: i32) -> EditSession {
    let base = base_mut(&mut item).unwrap();
    (base.x, base.y, base.name) = (x, y, "a".to_owned());
    let list = DisplayItems {
        items: vec![item],
        ..DisplayItems::default()
    };
    let mut session = EditSession::new(profile(), list);
    select(&mut session, "a");
    session
}

pub fn shape(width: i32, height: i32) -> DisplayItem {
    DisplayItem::Shape(ShapeItem {
        width,
        height,
        ..ShapeItem::default()
    })
}

/// Drags the handle by an offset and gives the item that results.
pub fn pull(session: &mut EditSession, handle: Handle, dx: f64, dy: f64) -> DisplayItem {
    let handles = session.handles(&measure);
    let from = handles.iter().find(|(one, _)| *one == handle).unwrap().1;
    let mut pointer = Pointer::new(Surface::Canvas);
    let (button, keys) = (Button::Left, Modifiers::default());
    let pressed = pointer.press(session, &stage(), from, button, keys);
    assert_eq!(pressed, Pressed::Resize(handle));
    let to = Point::new(from.x + dx, from.y + dy);
    pointer.moved(session, &stage(), to, keys);
    pointer.release(session, &stage());
    session.items()[0].clone()
}

pub fn frame(item: &DisplayItem) -> (i32, i32, i32, i32) {
    let base = item.base().unwrap();
    let bounds = measure(item).unwrap();
    let (w, h) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
    (base.x, base.y, w as i32, h as i32)
}
