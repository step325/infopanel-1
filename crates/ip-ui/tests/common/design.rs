//! The Design page over one profile with the items a test chooses.

use std::path::PathBuf;

use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Shape, TextureId, pos2, vec2};
use egui_kittest::kittest::Queryable;
use ip_editor::{EditSession, Node};
use ip_model::{DisplayItem, DisplayItems, GroupItem, ShapeItem, TextItem, write_display_items};
use ip_ui::{AppState, Page};

use super::{Fake, TempDir, Ui, guid, harness, state};

/// A text item at a position.
pub fn text_at(name: &str, x: i32, y: i32) -> DisplayItem {
    let mut text = TextItem::default();
    text.base.name = name.to_owned();
    (text.base.x, text.base.y) = (x, y);
    text.style.font = "Arial".to_owned();
    DisplayItem::Text(text)
}

/// A square shape of 50 at a position.
pub fn shape_at(name: &str, x: i32, y: i32) -> DisplayItem {
    let mut shape = ShapeItem {
        width: 50,
        height: 50,
        ..ShapeItem::default()
    };
    shape.base.name = name.to_owned();
    (shape.base.x, shape.base.y) = (x, y);
    DisplayItem::Shape(shape)
}

pub fn group(name: &str, items: Vec<DisplayItem>) -> DisplayItem {
    let mut group = GroupItem::default();
    group.base.name = name.to_owned();
    group.items = items;
    DisplayItem::Group(group)
}

/// A state whose only profile, `One`, holds these items on disk.
pub fn design_state(dir: &TempDir, items: Vec<DisplayItem>) -> AppState {
    let state = state(dir, &["One"]);
    let list = DisplayItems {
        items,
        ..DisplayItems::default()
    };
    state.store.save_items(&guid(1), &list).unwrap();
    state
}

pub fn design_on(mut state: AppState) -> Ui {
    state.go_to(Page::Design);
    let mut ui = harness(state, Fake::default());
    ui.set_size(vec2(1800.0, 2000.0));
    ui.run();
    ui
}

pub fn design(dir: &TempDir, items: Vec<DisplayItem>) -> Ui {
    design_on(design_state(dir, items))
}

pub fn session(ui: &Ui) -> &EditSession {
    &ui.state().state().sessions[&guid(1)]
}

pub fn name_of(item: &DisplayItem) -> String {
    item.base()
        .map(|base| base.name.clone())
        .unwrap_or_default()
}

fn walk(rows: &[Node], out: &mut Vec<String>) {
    for node in rows {
        let name = name_of(node.item());
        if matches!(node.item(), DisplayItem::Group(_)) {
            let mut inside = Vec::new();
            walk(node.children(), &mut inside);
            out.push(format!("{name}[{}]", inside.join(" ")));
        } else {
            out.push(name);
        }
    }
}

/// The list of the session as `a G[b c]`.
pub fn tree(ui: &Ui) -> String {
    let mut out = Vec::new();
    walk(session(ui).nodes(), &mut out);
    out.join(" ")
}

pub fn selected(ui: &Ui) -> Vec<String> {
    let session = session(ui);
    let ids = session.selected_ids();
    let mut found = Vec::new();
    let mut stack: Vec<&Node> = session.nodes().iter().rev().collect();
    while let Some(node) = stack.pop() {
        if ids.contains(&node.id()) {
            found.push(name_of(node.item()));
        }
        stack.extend(node.children().iter().rev());
    }
    found
}

/// The first item of the list, as it is now.
pub fn first_item(ui: &Ui) -> DisplayItem {
    session(ui).items()[0].clone()
}

/// The row of an item in the list: the button with its name.
pub fn row(ui: &Ui, name: &str) -> eframe::egui::Rect {
    ui.get_by_role_and_label(Role::Button, name).rect()
}

pub fn click_row(ui: &mut Ui, name: &str, modifiers: Modifiers) {
    ui.get_by_role_and_label(Role::Button, name)
        .click_modifiers(modifiers);
    ui.run();
}

/// Presses the left button at `from`, moves to `to` and lets go.
pub fn drag(ui: &mut Ui, from: Pos2, to: Pos2) {
    ui.drag_at(from);
    ui.run();
    ui.hover_at(pos2((from.x + to.x) / 2.0, (from.y + to.y) / 2.0));
    ui.run();
    ui.hover_at(to);
    ui.run();
    ui.drop_at(to);
    ui.run();
}

fn flatten(shape: &Shape, out: &mut Vec<Shape>) {
    match shape {
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| flatten(shape, out)),
        shape => out.push(shape.clone()),
    }
}

/// Every shape the last frame drew.
pub fn drawn(ui: &Ui) -> Vec<Shape> {
    let mut out = Vec::new();
    for clipped in &ui.output().shapes {
        flatten(&clipped.shape, &mut out);
    }
    out
}

/// Where the last frame drew pictures of its own, not the letters of the fonts.
pub fn pictures(ui: &Ui) -> Vec<eframe::egui::Rect> {
    drawn(ui)
        .iter()
        .filter_map(|shape| match shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                Some(mesh.calc_bounds())
            }
            _ => None,
        })
        .collect()
}

/// Where a point of the profile is on the screen, with the canvas at 100%.
pub fn on_canvas(ui: &Ui, x: f32, y: f32) -> Pos2 {
    ui.get_by_label("Canvas").rect().min + vec2(x, y)
}

/// Releases a key, which is when the editor acts on arrows and Delete.
pub fn tap(ui: &mut Ui, key: eframe::egui::Key) {
    ui.key_down(key);
    ui.run();
    ui.key_up(key);
    ui.run();
}

pub fn pointer_button(ui: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    ui.event(Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    });
    ui.run();
}

/// An automatic copy left on disk, holding one text.
pub fn leave_a_copy(state: &AppState, name: &str) -> PathBuf {
    let copy = state.store.dir().autosave_items(&guid(1));
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    let list = DisplayItems {
        items: vec![text_at(name, 0, 0)],
        ..DisplayItems::default()
    };
    std::fs::write(&copy, write_display_items(&list)).unwrap();
    copy
}
