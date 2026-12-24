//! What a field adds to its number: the keyboard and the two buttons of `NumberBox`.

use eframe::egui::{Button, Key, Modifiers, Sense, Ui};

use super::Rule;
use crate::text::{DECREASE, INCREASE};

/// What Up, Down, PageUp and PageDown ask for; they are taken from the text box.
pub(super) fn keyed(ui: &mut Ui, rule: &Rule) -> f64 {
    ui.input_mut(|input| {
        let mut count = |key| input.count_and_consume_key(Modifiers::NONE, key) as f64;
        let small = count(Key::ArrowUp) - count(Key::ArrowDown);
        let large = count(Key::PageUp) - count(Key::PageDown);
        small * rule.step + large * rule.large
    })
}

/// The buttons beside the box, which take no focus: Tab goes from box to box.
pub(super) fn buttons(ui: &mut Ui, label: &str, rule: &Rule) -> f64 {
    let mut delta = 0.0;
    for (glyph, word, step) in [("+", INCREASE, rule.step), ("-", DECREASE, -rule.step)] {
        let button = ui.add(Button::new(glyph).small().sense(Sense::CLICK));
        ui.ctx().accesskit_node_builder(button.id, |node| {
            node.set_label(format!("{word} {label}"));
        });
        if button.clicked() {
            delta += step;
        }
    }
    delta
}
