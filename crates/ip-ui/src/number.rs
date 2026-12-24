//! The one numeric field of the interface, as the `NumberBox` of the original: a text box
//! whose text reaches the model when the box is left, not digit by digit. What is typed
//! waits in a draft (see [`draft`]); Up and Down apply it and step.

mod draft;

use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, TextEdit, Ui};

pub(crate) use draft::{Target, after_drawing, before_drawing, commit_all};

/// The limits of a field, those of the `.xaml` of the original.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rule {
    min: f64,
    max: f64,
    step: f64,
    decimals: usize,
    /// A typed number below this is refused, as the setters of the original do, instead
    /// of being brought inside the limits.
    least: f64,
}

impl Rule {
    /// Whole numbers between the limits, stepped by one.
    pub(crate) const fn whole(min: i32, max: i32) -> Self {
        Self::new(min as f64, max as f64)
    }

    /// Numbers between the limits, without decimals until [`Rule::decimals`] says.
    pub(crate) const fn new(min: f64, max: f64) -> Self {
        Self {
            min,
            max,
            step: 1.0,
            decimals: 0,
            least: f64::MIN,
        }
    }

    /// A size: zero or less is refused (`Models/Profile.cs`, `TextDisplayItem.cs`).
    pub(crate) const fn size(largest: i32) -> Self {
        let mut rule = Self::whole(1, largest);
        rule.least = 1.0;
        rule
    }

    /// What Up and Down add.
    pub(crate) const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// The decimals the field takes and shows at most.
    pub(crate) const fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// The value with the decimals it needs, up to those of the field.
    fn shown(&self, value: f64) -> String {
        let mut text = format!("{value:.*}", self.decimals);
        if text.contains('.') {
            let kept = text.trim_end_matches('0').trim_end_matches('.').len();
            text.truncate(kept);
        }
        if text == "-0" { "0".to_owned() } else { text }
    }

    fn rounded(&self, value: f64) -> f64 {
        self.shown(value).parse().unwrap_or(value)
    }

    /// The value a typed text stands for; `None` if the model has to keep its own.
    fn accept(&self, text: &str) -> Option<f64> {
        let mut number = typed_number(text)?;
        // A field of whole numbers truncates, as `(int)` does.
        if self.decimals == 0 {
            number = number.trunc();
        }
        let number = self.rounded(number);
        (number >= self.least).then(|| number.clamp(self.min, self.max))
    }

    fn stepped(&self, from: f64, steps: f64) -> f64 {
        let next = self.rounded(from + self.step * steps);
        next.clamp(self.min, self.max)
    }
}

/// A typed number, with a comma or a point before the decimals: the original reads it in
/// the language of the system.
fn typed_number(text: &str) -> Option<f64> {
    let plain = text.trim().replace(',', ".").replace('\u{2212}', "-");
    plain
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

/// How many steps the arrows ask for; they are taken from the text box.
fn arrows(ui: &mut Ui) -> f64 {
    ui.input_mut(|input| {
        let up = input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp);
        let down = input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown);
        up as f64 - down as f64
    })
}

/// A numeric field with its label, showing `value`. What the user puts in it is written
/// to `target` by [`before_drawing`] or [`after_drawing`], never by the field itself.
pub(crate) fn field(ui: &mut Ui, label: &str, rule: Rule, value: f64, target: Target) {
    ui.horizontal(|ui| {
        let name = ui.label(label).id;
        let id = ui.make_persistent_id(label);
        let focused = ui.is_enabled() && ui.memory(|memory| memory.has_focus(id));
        let steps = if focused { arrows(ui) } else { 0.0 };
        let held = draft::held(ui.ctx(), id);
        let shown = rule.shown(value);
        let mut text = held.clone().unwrap_or_else(|| shown.clone());
        if steps != 0.0 {
            let from = held.as_deref().and_then(|text| rule.accept(text));
            text = rule.shown(rule.stepped(from.unwrap_or(value), steps));
        }
        let edit = TextEdit::singleline(&mut text).id(id).desired_width(70.0);
        let edit = ui.add(edit).labelled_by(name);
        ui.ctx()
            .accesskit_node_builder(edit.id, |node| node.set_role(Role::SpinButton));
        if held.is_some() || edit.changed() || steps != 0.0 {
            let stepped = steps != 0.0;
            draft::keep(ui, &edit, text, shown, (rule, target), stepped);
        }
    });
}
