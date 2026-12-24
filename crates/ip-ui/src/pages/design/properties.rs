//! Below the canvas: the properties of the first selected item (`DesignPage.xaml.cs:429`).
//! The panels work on a copy of the item, and only what they changed goes back to the
//! session, so that showing an item never changes it (`TextProperties.xaml.cs:93-215`
//! does).

mod bar;
mod chart;
mod common;
mod date;
mod donut;
mod font;
mod gauge;
mod graph;
mod group;
mod guide;
mod image;
mod pick;
mod sensor;
mod shape;
mod table;
mod text;
mod thumbnail;

use std::time::Instant;

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};
use ip_editor::{ItemId, Node, kind, same_value};
use ip_model::{DisplayItem, Guid};

use crate::pages::Screen;
use crate::text::properties as words;

pub(crate) use gauge::Picks;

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

/// The panels of the kind of the item. Every kind is named, so that a new one is not
/// forgotten.
fn panels(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    match item {
        DisplayItem::Text(_)
        | DisplayItem::Sensor(_)
        | DisplayItem::TableSensor(_)
        | DisplayItem::Clock(_)
        | DisplayItem::Calendar(_) => text_family(ui, screen, at, item),
        DisplayItem::Image(_) | DisplayItem::HttpImage(_) | DisplayItem::SensorImage(_) => {
            image::show(ui, screen, at, item);
        }
        DisplayItem::Gauge(it) => gauge::show(ui, screen, at, it),
        DisplayItem::Graph(it) => graph::show(ui, at, it),
        DisplayItem::Bar(it) => bar::show(ui, at, it),
        DisplayItem::Donut(it) => donut::show(ui, at, it),
        DisplayItem::Shape(it) => shape::show(ui, at, it),
        DisplayItem::Guide(it) => guide::show(ui, at, it),
        DisplayItem::Group(it) => group::show(ui, it),
        DisplayItem::Opaque(_) => {
            ui.label(words::UNKNOWN_KIND);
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
    if !same_value(&item, &before)
        && let Some(session) = screen.state.sessions.get_mut(&guid)
    {
        session.update_item(id, Instant::now(), |current| *current = item);
    }
}
