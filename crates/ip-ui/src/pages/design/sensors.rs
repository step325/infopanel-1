//! The left side: the buttons that add items and the three trees of sensors.

mod pick;
mod source;
mod tree;

use eframe::egui::{Panel, ScrollArea, TextEdit, Ui};
use ip_editor::{NewItem, TreeNode, filter_tree};
use ip_model::Guid;

use crate::pages::Screen;
use crate::pages::design::view::Source;
use crate::text::design as text;

/// The buttons of the original that add an item without a sensor (`CommonActions.xaml`).
const ADD: [(&str, NewItem); 7] = [
    (text::ADD_TEXT, NewItem::Text),
    (text::ADD_IMAGE, NewItem::Image),
    (text::ADD_CLOCK, NewItem::Clock),
    (text::ADD_CALENDAR, NewItem::Calendar),
    (text::ADD_SHAPE, NewItem::Shape),
    (text::ADD_GROUP, NewItem::Group),
    (text::ADD_GUIDE, NewItem::Guide),
];

pub(super) fn add(screen: &mut Screen<'_>, guid: Guid, item: &NewItem) {
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return;
    };
    if let Err(error) = session.add(item) {
        screen.fail(text::OPEN_FAILED, &error);
    }
}

fn adding(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    ui.horizontal_wrapped(|ui| {
        for (label, item) in &ADD {
            if ui.button(*label).clicked() {
                add(screen, guid, item);
            }
        }
    });
}

fn tabs(ui: &mut Ui, source: &mut Source) {
    ui.horizontal(|ui| {
        ui.selectable_value(source, Source::HwInfo, text::HWINFO);
        ui.selectable_value(source, Source::Libre, text::LIBRE);
        ui.selectable_value(source, Source::Plugins, text::PLUGINS);
    });
}

fn search_box(ui: &mut Ui, query: &mut String) {
    ui.horizontal(|ui| {
        let name = ui.label(text::SEARCH_SENSORS).id;
        ui.add(TextEdit::singleline(query).desired_width(140.0))
            .labelled_by(name);
    });
}

fn trees(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, roots: &[TreeNode]) {
    let query = screen.view.design.sensor_search.clone();
    let searching = !query.trim().is_empty();
    let found;
    let shown = if searching {
        found = filter_tree(roots, &query);
        &found[..]
    } else {
        roots
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let mut chosen = tree::Chosen::default();
        tree::show(
            ui,
            shown,
            searching,
            &screen.view.design.picked,
            &mut chosen,
        );
        if let Some(key) = chosen.sensor {
            screen.view.design.picked = Some(key);
        }
        if let Some(item) = chosen.add {
            add(screen, guid, &item);
        }
    });
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    adding(ui, screen, guid);
    ui.separator();
    tabs(ui, &mut screen.view.design.source);
    let Some(roots) = source::roots(ui, screen) else {
        return;
    };
    search_box(ui, &mut screen.view.design.sensor_search);
    Panel::bottom("design picked sensor")
        .resizable(false)
        .show(ui, |ui| pick::show(ui, screen, guid, &roots));
    trees(ui, screen, guid, &roots);
}
