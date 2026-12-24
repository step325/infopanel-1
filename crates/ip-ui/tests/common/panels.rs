//! The Design page with one item selected, and what the panel tests read and do.

use std::path::PathBuf;

use eframe::egui::{Modifiers, accesskit::Role, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use ip_model::{DisplayItem, ItemBase};

use super::{TempDir, Ui, click_row, design, first_item, guid, name_of};

/// The page with `item` alone, selected.
pub fn opened(dir: &TempDir, item: DisplayItem) -> Ui {
    let name = name_of(&item);
    let mut ui = design(dir, vec![item]);
    click_row(&mut ui, &name, Modifiers::NONE);
    ui
}

/// The first item of the list as its own type.
macro_rules! read {
    ($ui:expr, $variant:path) => {
        match first_item($ui) {
            $variant(item) => item,
            other => panic!("another kind: {other:?}"),
        }
    };
}
pub(crate) use read;

pub fn base_of(ui: &Ui) -> ItemBase {
    first_item(ui).base().unwrap().clone()
}

/// Drags a slider by `x` points from its middle.
pub fn drag_slider(ui: &mut Ui, label: &str, x: f32) {
    let rect = ui.get_by_role_and_label(Role::Slider, label).rect();
    ui.drag_at(rect.center());
    ui.run();
    let end = pos2(rect.center().x + x, rect.center().y);
    ui.hover_at(end);
    ui.run();
    ui.drop_at(end);
    ui.run();
}

/// Far beyond the two ends of a slider.
pub const FAR: f32 = 3000.0;

pub fn disabled(ui: &Ui, role: Role, label: &str) -> bool {
    let found = ui.get_by_role_and_label(role, label);
    found.accesskit_node().is_disabled()
}

/// A file of this content in the temporary folder, in a subfolder of its own.
pub fn a_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let folder = dir.path().join("picked");
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// The files among the assets of the profile, sorted.
pub fn assets(ui: &Ui) -> Vec<String> {
    let folder = ui.state().state().store.dir().assets(&guid(1));
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let name = |entry: std::fs::DirEntry| entry.file_name().to_string_lossy().into_owned();
    let mut names: Vec<String> = entries.map(|entry| name(entry.unwrap())).collect();
    names.sort();
    names
}

/// The notices are drawn over the page: makes room for a tall test.
pub fn resize(ui: &mut Ui, width: f32, height: f32) {
    ui.set_size(vec2(width, height));
    ui.run();
}

/// Whether the text box of this label holds `value`.
pub fn shows_value(ui: &Ui, label: &str, value: &str) -> bool {
    let found = ui.get_by_role_and_label(Role::TextInput, label);
    found.accesskit_node().value().as_deref() == Some(value)
}

pub fn count_containing(ui: &Ui, part: &str) -> usize {
    ui.query_all_by_label_contains(part).count()
}
