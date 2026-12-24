//! Below the canvas: the properties of the first selected item (`DesignPage.xaml.cs:429`).
//! The panels work on a copy of the item, and only what they changed goes back to the
//! session, so that showing an item never changes it (`TextProperties.xaml.cs:93-215`
//! does).

mod common;
mod date;
mod font;
mod sensor;
mod table;
mod text;

use std::time::Instant;

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};
use ip_editor::{ItemId, Node, kind};
use ip_model::{DisplayItem, Guid};

use crate::pages::Screen;
use crate::text::properties as words;

/// The item of the panels, for the fields that write to it.
type At = (Guid, ItemId);

fn find(rows: &[Node], id: ItemId) -> Option<&Node> {
    rows.iter().find_map(|node| {
        (node.id() == id)
            .then_some(node)
            .or_else(|| find(node.children(), id))
    })
}

/// The text panel and, beside it, that of the kind of the item.
fn text_family(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    ui.columns(2, |columns| {
        text::show(&mut columns[0], screen, at, item);
        let second = &mut columns[1];
        match item {
            DisplayItem::Sensor(it) => sensor::show(second, at, it),
            DisplayItem::TableSensor(it) => table::show(second, at, it),
            DisplayItem::Clock(it) => date::show(second, screen, &mut it.format, true),
            DisplayItem::Calendar(it) => date::show(second, screen, &mut it.format, false),
            _ => {}
        }
    });
}

/// The panels of the kind of the item; only the text family has its own for now. Every
/// kind is named, so that a new one is not forgotten.
fn panels(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    match item {
        DisplayItem::Text(_)
        | DisplayItem::Sensor(_)
        | DisplayItem::TableSensor(_)
        | DisplayItem::Clock(_)
        | DisplayItem::Calendar(_) => text_family(ui, screen, at, item),
        DisplayItem::Image(_)
        | DisplayItem::HttpImage(_)
        | DisplayItem::SensorImage(_)
        | DisplayItem::Gauge(_)
        | DisplayItem::Graph(_)
        | DisplayItem::Bar(_)
        | DisplayItem::Donut(_)
        | DisplayItem::Shape(_)
        | DisplayItem::Guide(_)
        | DisplayItem::Group(_)
        | DisplayItem::Opaque(_) => {
            ui.label(words::NOT_YET);
        }
    }
}

fn header(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, item: &DisplayItem) {
    let name = item
        .base()
        .map(|base| base.name.as_str())
        .unwrap_or_default();
    ui.horizontal(|ui| {
        ui.strong(format!("{name} ({})", kind(item)));
        if ui.button(words::CLOSE).clicked()
            && let Some(session) = screen.state.sessions.get_mut(&guid)
        {
            session.clear_selection();
        }
    });
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    // Without this the panel would shrink to the one line of an empty selection.
    ui.set_min_size(ui.available_size());
    let Some(session) = screen.state.sessions.get(&guid) else {
        return;
    };
    let first = session.first_selected();
    let found = first.and_then(|id| find(session.nodes(), id).map(|node| (id, node)));
    let Some((id, node)) = found else {
        ui.label(words::NOTHING);
        return;
    };
    let before = node.item().clone();
    let mut item = before.clone();
    header(ui, screen, guid, &item);
    Panel::right("design common properties")
        .resizable(false)
        .show(ui, |ui| {
            ui.push_id((guid, id), |ui| common::show(ui, screen, (guid, id), &item));
        });
    CentralPanel::default().show(ui, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            // Another item starts with fresh controls.
            ui.push_id((guid, id), |ui| panels(ui, screen, (guid, id), &mut item));
        });
    });
    if item != before
        && let Some(session) = screen.state.sessions.get_mut(&guid)
    {
        session.update_item(id, Instant::now(), |current| *current = item);
    }
}
