//! What one row shows.

use eframe::egui::{Button, Color32, Rect, RichText, Role, Sense, Ui, WidgetInfo};
use ip_editor::{EditSession, ItemId, Node, kind};
use ip_model::{DisplayItem, ImageProperties};

use super::Action;
use crate::text::design as text;

/// Points each level of groups is moved to the right.
const INDENT: f32 = 18.0;

pub(in super::super) struct Row {
    pub id: ItemId,
    pub parent: Option<ItemId>,
    /// Its place in the list that holds it.
    pub index: usize,
    depth: usize,
    name: String,
    kind: &'static str,
    source: String,
    position: String,
    locked: bool,
    hidden: bool,
    selected: bool,
    /// For a group: open or not, and how many items it holds.
    pub group: Option<(bool, usize)>,
    /// A path of the item is one the program does not open.
    refused: bool,
}

/// The source of the sensor of an item, as the file names it.
fn source(item: &DisplayItem) -> String {
    let binding = match item {
        DisplayItem::Sensor(it) => &it.binding,
        DisplayItem::Graph(it) => &it.binding,
        DisplayItem::Bar(it) => &it.binding,
        DisplayItem::Donut(it) => &it.binding,
        DisplayItem::Gauge(it) => &it.binding,
        DisplayItem::SensorImage(it) => &it.binding,
        DisplayItem::HttpImage(it) => &it.binding,
        DisplayItem::TableSensor(it) => return it.sensor_type.as_xml().to_owned(),
        _ => return String::new(),
    };
    binding.sensor_type.as_xml().to_owned()
}

/// Network and device paths are refused for pictures and videos (`ip-paths`).
fn refused(item: &DisplayItem) -> bool {
    let bad = |image: &ImageProperties| {
        let path = image.file_path.as_deref();
        path.is_some_and(ip_paths::is_remote_or_device)
    };
    match item {
        DisplayItem::Image(it) => bad(&it.image),
        DisplayItem::SensorImage(it) => bad(&it.image),
        DisplayItem::Gauge(it) => it.images.iter().any(|image| match image {
            ip_model::GaugeImage::Image(image) => bad(&image.image),
            ip_model::GaugeImage::Opaque(_) => false,
        }),
        _ => false,
    }
}

fn row(session: &EditSession, node: &Node, place: (Option<ItemId>, usize, usize)) -> Row {
    let (parent, index, depth) = place;
    let item = node.item();
    let base = item.base();
    Row {
        id: node.id(),
        parent,
        index,
        depth,
        name: base.map(|base| base.name.clone()).unwrap_or_default(),
        kind: kind(item),
        source: source(item),
        position: base.map_or_else(String::new, |base| format!("{}, {}", base.x, base.y)),
        locked: base.is_some_and(|base| base.is_locked),
        hidden: base.is_some_and(|base| base.hidden),
        selected: session.is_selected(node.id()),
        group: match item {
            DisplayItem::Group(group) => Some((group.is_expanded, node.children().len())),
            _ => None,
        },
        refused: refused(item),
    }
}

fn walk(
    session: &EditSession,
    nodes: &[Node],
    place: (Option<ItemId>, usize),
    rows: &mut Vec<Row>,
) {
    let (parent, depth) = place;
    for (index, node) in nodes.iter().enumerate() {
        add(session, node, (parent, index, depth), rows);
    }
}

fn add(
    session: &EditSession,
    node: &Node,
    place: (Option<ItemId>, usize, usize),
    rows: &mut Vec<Row>,
) {
    let found = row(session, node, place);
    let open = found.group.is_some_and(|(open, _)| open);
    rows.push(found);
    // A file may hold a group within a group, though the editor never makes one.
    if open {
        walk(
            session,
            node.children(),
            (Some(node.id()), place.2 + 1),
            rows,
        );
    }
}

/// The rows to draw of the top items in `top`, each open group followed by its items.
pub(super) fn collect(session: &EditSession, top: &[ItemId]) -> Vec<Row> {
    let mut rows = Vec::new();
    for (index, node) in session.nodes().iter().enumerate() {
        if top.contains(&node.id()) {
            add(session, node, (None, index, 0), &mut rows);
        }
    }
    rows
}

/// A box whose name for a screen reader says which item it belongs to.
fn switch(ui: &mut Ui, value: bool, label: &str, name: &str) -> Option<bool> {
    let mut now = value;
    let response = ui.checkbox(&mut now, label);
    let full = format!("{label} {name}");
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, now, &full));
    response.changed().then_some(now)
}

impl Row {
    fn name_button(&self, ui: &mut Ui, actions: &mut Vec<Action>, reveal: bool) {
        let button = Button::selectable(self.selected, &self.name).sense(Sense::click_and_drag());
        let response = ui.add(button);
        // The name, not the row: a row wider than the list would move it sideways.
        if reveal {
            response.scroll_to_me(None);
        }
        if response.clicked() {
            actions.push(Action::Click(self.id));
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(super::super::drop::Dragged(self.id));
            actions.push(Action::Drag(self.id));
        }
        if self.group.is_none() {
            return;
        }
        response.context_menu(|ui| {
            if ui.button(text::UNGROUP).clicked() {
                actions.push(Action::Ungroup(self.id));
                ui.close();
            }
            if ui.button(text::DELETE_GROUP).clicked() {
                actions.push(Action::Delete(self.id));
                ui.close();
            }
        });
    }

    /// Draws the row and gives where it is.
    pub(super) fn show(&self, ui: &mut Ui, actions: &mut Vec<Action>, reveal: bool) -> Rect {
        let drawn = ui.horizontal(|ui| {
            ui.add_space(self.depth as f32 * INDENT);
            if let Some((open, _)) = self.group {
                let label = if open { text::COLLAPSE } else { text::EXPAND };
                if ui.small_button(label).clicked() {
                    actions.push(Action::Expand(self.id, !open));
                }
            }
            ui.label(RichText::new(self.kind).small().weak());
            self.name_button(ui, actions, reveal);
            if let Some((_, count)) = self.group {
                ui.label(format!("{count} Items"));
            }
            ui.label(RichText::new(&self.source).small().weak());
            ui.label(RichText::new(&self.position).small());
            if let Some(locked) = switch(ui, self.locked, text::LOCK, &self.name) {
                actions.push(Action::Lock(self.id, locked));
            }
            if let Some(visible) = switch(ui, !self.hidden, text::VISIBLE, &self.name) {
                actions.push(Action::Hide(self.id, !visible));
            }
        });
        if self.refused {
            ui.colored_label(Color32::from_rgb(218, 54, 51), text::REJECTED_PATH);
        }
        drawn.response.rect
    }
}
