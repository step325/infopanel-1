//! What a field adds to its number: the keyboard and the two buttons of `NumberBox`.

use eframe::egui::{Button, Key, Modifiers, Rect, Response, Sense, Ui};

use super::Rule;
use crate::text::{DECREASE, INCREASE};

/// A held button repeats its step after `DELAY` seconds, then every `EVERY`. Our choice:
/// the `RepeatButton` of the original takes both from the keyboard settings of Windows.
const DELAY: f64 = 0.5;
const EVERY: f64 = 0.05;

/// A button being held: when it was pressed, and when it steps again.
#[derive(Clone, Copy)]
struct Held {
    since: f64,
    next: f64,
}

/// What Up, Down, PageUp and PageDown ask for; they are taken from the text box.
pub(super) fn keyed(ui: &mut Ui, rule: &Rule) -> f64 {
    ui.input_mut(|input| {
        let mut count = |key| input.count_and_consume_key(Modifiers::NONE, key) as f64;
        let small = count(Key::ArrowUp) - count(Key::ArrowDown);
        let large = count(Key::PageUp) - count(Key::PageDown);
        small * rule.step + large * rule.large
    })
}

/// Whether the button steps in this frame: at the press, as a `RepeatButton`, then again
/// while the pointer stays down on it. A click with no press held steps too (a screen
/// reader).
fn steps(ui: &Ui, button: &Response) -> bool {
    let (now, since, down) = ui.input(|input| {
        let pointer = &input.pointer;
        (
            input.time,
            pointer.press_start_time(),
            pointer.primary_down(),
        )
    });
    let held: Option<Held> = ui.data(|data| data.get_temp(button.id));
    let Some(since) = since.filter(|_| down && button.is_pointer_button_down_on()) else {
        ui.data_mut(|data| data.remove::<Held>(button.id));
        return held.is_none() && button.clicked();
    };
    let held = held.filter(|held| held.since == since);
    let due = held.is_none_or(|held| button.contains_pointer() && now >= held.next);
    let next = match held {
        None => now + DELAY,
        Some(_) if due => now + EVERY,
        Some(held) => held.next,
    };
    ui.data_mut(|data| data.insert_temp(button.id, Held { since, next }));
    if button.contains_pointer() {
        let wait = std::time::Duration::from_secs_f64((next - now).max(0.0));
        ui.ctx().request_repaint_after(wait);
    }
    due
}

/// The buttons beside the box, which take no focus: Tab goes from box to box. Returns
/// what they add and where they are.
pub(super) fn buttons(ui: &mut Ui, label: &str, rule: &Rule) -> (f64, Rect) {
    let mut delta = 0.0;
    let mut area = Rect::NOTHING;
    for (glyph, word, step) in [("+", INCREASE, rule.step), ("-", DECREASE, -rule.step)] {
        // Sensing a drag too: egui lets go of a click held too long.
        let sense = Sense::CLICK | Sense::DRAG;
        let button = ui.add(Button::new(glyph).small().sense(sense));
        ui.ctx().accesskit_node_builder(button.id, |node| {
            node.set_label(format!("{word} {label}"));
        });
        area = area.union(button.rect);
        if steps(ui, &button) {
            delta += step;
        }
    }
    (delta, area)
}
