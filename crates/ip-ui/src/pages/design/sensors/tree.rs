//! A tree of sensors.

use eframe::egui::{CollapsingHeader, Ui};
use ip_editor::{NewItem, SensorKey, TreeContent, TreeKey, TreeNode};

use crate::text::design as text;

/// What was clicked in the tree.
#[derive(Default)]
pub(super) struct Chosen {
    pub sensor: Option<SensorKey>,
    /// The text with the name of a piece of hardware.
    pub add: Option<NewItem>,
}

/// Draws the nodes; with `open` every branch is shown, as during a search.
pub(super) fn show(
    ui: &mut Ui,
    nodes: &[TreeNode],
    open: bool,
    picked: &Option<SensorKey>,
    chosen: &mut Chosen,
) {
    for node in nodes {
        match &node.content {
            TreeContent::Sensor(leaf) => {
                let selected = picked.as_ref() == Some(&leaf.pick.key);
                if ui.selectable_label(selected, &node.name).clicked() {
                    chosen.sensor = Some(leaf.pick.key.clone());
                }
            }
            TreeContent::Branch | TreeContent::Hardware => {
                branch(ui, node, open, picked, chosen);
            }
        }
    }
}

/// A name for the header that is the same from one round to the next.
fn salt(key: &TreeKey) -> String {
    format!("{key:?}")
}

fn branch(
    ui: &mut Ui,
    node: &TreeNode,
    open: bool,
    picked: &Option<SensorKey>,
    chosen: &mut Chosen,
) {
    CollapsingHeader::new(&node.name)
        .id_salt(salt(&node.key))
        .open(open.then_some(true))
        .show(ui, |ui| {
            if let Some(item) = node.hardware_text()
                && ui.small_button(text::ADD_NAME).clicked()
            {
                chosen.add = Some(item);
            }
            show(ui, &node.children, open, picked, chosen);
        });
}
