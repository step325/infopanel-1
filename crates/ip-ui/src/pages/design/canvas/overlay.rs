//! What the editor draws over the picture (`PanelDraw.cs:50-198`): the grid and the
//! blinking boxes while a selected item is drawn, the group a drag would enter, and the
//! handles of the item that can be resized.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use ip_editor::{Bounds, EditSession, Node};
use ip_model::{DisplayItem, EditorSettings, Guid, Profile};

use crate::Backend;
use crate::color::parse;
use crate::pages::Screen;

const TARGET: Color32 = Color32::from_rgb(255, 165, 0);
/// The closest lines of the grid, as the settings page allows.
const FINEST_GRID: f32 = 5.0;
/// The boxes of the selection are lit for the first part of each cycle, in seconds
/// (`PanelDraw.cs:76-84`).
const LIT: f64 = 0.6;
const CYCLE: f64 = 1.0;

/// Where a point of the profile is on the screen.
#[derive(Clone, Copy)]
struct View {
    origin: Pos2,
    zoom: f32,
}

impl View {
    fn at(self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.zoom
    }
}

fn color(text: &str, otherwise: Color32) -> Color32 {
    parse(text).map_or(otherwise, |[red, green, blue, alpha]| {
        Color32::from_rgba_unmultiplied(red, green, blue, alpha)
    })
}

fn grid(painter: &Painter, rect: Rect, settings: &EditorSettings, zoom: f32) {
    let spacing = settings.grid_lines_spacing.max(FINEST_GRID) * zoom;
    let stroke = Stroke::new(1.0, color(&settings.grid_lines_color, Color32::GRAY));
    // The first line is one space in, not on the edge (`PanelDraw.cs:58`).
    let lines = |length: f32| {
        let inside = (1..).map(move |i| i as f32 * spacing);
        inside
            .take_while(move |at| *at < length)
            .map(move |at| at + 0.5 * zoom)
    };
    for x in lines(rect.width()) {
        painter.vline(rect.left() + x, rect.y_range(), stroke);
    }
    for y in lines(rect.height()) {
        painter.hline(rect.x_range(), rect.top() + y, stroke);
    }
}

/// Whether the boxes of the selection are lit now; asks to be drawn again when that
/// changes.
fn lit(ui: &Ui) -> bool {
    let phase = ui.input(|input| input.time) % CYCLE;
    let on = phase < LIT;
    let until = if on { LIT } else { CYCLE };
    ui.ctx().request_repaint_after_secs((until - phase) as f32);
    on
}

/// The box of an item, turned around its center.
fn outline(painter: &Painter, view: View, bounds: Bounds, rotation: i32, stroke: Stroke) {
    let center = view.at(
        (bounds.left + bounds.right) / 2.0,
        (bounds.top + bounds.bottom) / 2.0,
    );
    let turn = eframe::egui::emath::Rot2::from_angle((rotation as f32).to_radians());
    let corner = |x: f32, y: f32| center + turn * (view.at(x, y) - center);
    let corners = vec![
        corner(bounds.left, bounds.top),
        corner(bounds.right, bounds.top),
        corner(bounds.right, bounds.bottom),
        corner(bounds.left, bounds.bottom),
    ];
    painter.add(Shape::closed_line(corners, stroke));
}

fn union(one: Bounds, two: Bounds) -> Bounds {
    Bounds::new(
        one.left.min(two.left),
        one.top.min(two.top),
        one.right.max(two.right),
        one.bottom.max(two.bottom),
    )
}

/// What the overlay is drawn from.
struct Drawing<'a> {
    painter: Painter,
    view: View,
    session: &'a EditSession,
    profile: &'a Profile,
    backend: &'a dyn Backend,
}

impl Drawing<'_> {
    fn bounds(&self, node: &Node) -> Option<Bounds> {
        if matches!(node.item(), DisplayItem::Group(_)) {
            let inside = node.children().iter();
            return inside.filter_map(|child| self.bounds(child)).reduce(union);
        }
        self.backend.measure(self.profile, node.item())
    }

    /// The boxes of the selected items that are drawn, each with its rotation: a group
    /// has none of its own, a hidden one none at all.
    fn boxes(&self, rows: &[Node], found: &mut Vec<(Bounds, i32)>) {
        for node in rows {
            let base = node.item().base().filter(|base| !base.hidden);
            let Some(base) = base else {
                continue;
            };
            let group = matches!(node.item(), DisplayItem::Group(_));
            if !group
                && self.session.is_selected(node.id())
                && let Some(bounds) = self.bounds(node)
            {
                found.push((bounds, base.rotation));
            }
            self.boxes(node.children(), found);
        }
    }

    fn handles(&self, stroke: Stroke) {
        let measure = |item: &DisplayItem| self.backend.measure(self.profile, item);
        for (_, at) in self.session.handles(&measure) {
            let center = self.view.at(at.x as f32, at.y as f32);
            let square = Rect::from_center_size(center, vec2(8.0, 8.0));
            self.painter
                .rect(square, 0.0, Color32::WHITE, stroke, StrokeKind::Middle);
        }
    }
}

pub(super) fn paint(ui: &Ui, screen: &mut Screen<'_>, guid: Guid, rect: Rect, zoom: f32) {
    let Some(session) = screen.state.sessions.get(&guid) else {
        return;
    };
    let drawing = Drawing {
        painter: ui.painter_at(rect),
        view: View {
            origin: pos2(rect.left(), rect.top()),
            zoom,
        },
        session,
        profile: session.profile(),
        backend: &*screen.backend,
    };
    let settings = &screen.state.settings.editor;
    let chosen = parse(&settings.selected_item_color);
    let selected = Stroke::new(2.0, color(&settings.selected_item_color, Color32::GREEN));
    if !session.selected_ids().is_empty() {
        let mut boxes = Vec::new();
        drawing.boxes(session.nodes(), &mut boxes);
        // As the original, the grid comes with the boxes (`PanelDraw.cs:50`).
        if !boxes.is_empty() {
            if settings.show_grid_lines {
                grid(&drawing.painter, rect, settings, zoom);
            }
            // No box for a color that cannot be read.
            if chosen.is_some() && lit(ui) {
                for (bounds, rotation) in boxes {
                    outline(&drawing.painter, drawing.view, bounds, rotation, selected);
                }
            }
        }
        drawing.handles(selected);
    }
    let target = screen.view.design.pointer.pointer.drop_target(session);
    let mut rows = session.nodes().iter();
    if let Some(node) = rows.find(|node| Some(node.id()) == target)
        && let Some(bounds) = drawing.bounds(node)
    {
        let stroke = Stroke::new(3.0, TARGET);
        outline(&drawing.painter, drawing.view, bounds, 0, stroke);
    }
}
