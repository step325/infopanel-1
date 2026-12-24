//! What is typed and not yet in the model (see [`super::apply`] for when it gets there).

use eframe::egui::{Context, Id, Rect, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, Profile, Settings};
use ip_plugins::ConfigType;

use super::Rule;

/// A setting of a plugin.
#[derive(Debug, Clone)]
pub(crate) struct SettingRef {
    pub key: String,
    pub plugin_id: String,
    pub property: String,
    pub kind: ConfigType,
}

impl SettingRef {
    pub(crate) fn new((key, plugin_id, property): (&str, &str, &str), kind: ConfigType) -> Self {
        Self {
            key: key.to_owned(),
            plugin_id: plugin_id.to_owned(),
            property: property.to_owned(),
            kind,
        }
    }
}

/// Where the value of a field goes.
#[derive(Debug, Clone)]
pub(crate) enum Target {
    Profile(Guid, fn(&mut Profile, f64)),
    Item(Guid, ItemId, fn(&mut DisplayItem, f64)),
    Settings(fn(&mut Settings, f64)),
    /// A line of text of the settings.
    SettingsLine(fn(&mut Settings, &str)),
    /// A line of text of an item (see [`super::line`]).
    Line(Guid, ItemId, fn(&mut DisplayItem, &str)),
    /// A number or a text of a plugin. Its widgets are told apart by the ids around them.
    Setting(SettingRef),
}

impl Target {
    /// The profile and the item written to.
    pub(super) fn owner(&self) -> (Option<Guid>, Option<ItemId>) {
        match self {
            Self::Profile(guid, _) => (Some(*guid), None),
            Self::Item(guid, id, _) | Self::Line(guid, id, _) => (Some(*guid), Some(*id)),
            Self::Settings(_) | Self::SettingsLine(_) | Self::Setting(_) => (None, None),
        }
    }
}

/// What a field holds in the frame being drawn.
pub(super) struct Typed {
    pub(super) text: String,
    /// The value of the model.
    pub(super) value: f64,
    /// The text was changed in this frame.
    pub(super) changed: bool,
    /// A step was asked: to be applied at once.
    pub(super) stepped: bool,
    /// The box and its buttons.
    pub(super) area: Rect,
}

#[derive(Clone)]
pub(super) struct Draft {
    pub(super) id: Id,
    pub(super) text: String,
    pub(super) value: f64,
    /// The text has not reached the model.
    pub(super) unwritten: bool,
    pub(super) rect: Rect,
    pub(super) rule: Rule,
    pub(super) target: Target,
    /// A step was asked: to be applied at once.
    pub(super) stepped: bool,
}

fn key() -> Id {
    Id::unique("number drafts")
}

pub(super) fn take(ctx: &Context) -> Vec<Draft> {
    ctx.data_mut(|data| data.remove_temp(key()))
        .unwrap_or_default()
}

pub(super) fn put(ctx: &Context, drafts: Vec<Draft>) {
    ctx.data_mut(|data| data.insert_temp(key(), drafts));
}

/// The text waiting in a field.
pub(super) fn held(ctx: &Context, id: Id) -> Option<String> {
    let drafts: Vec<Draft> = ctx.data(|data| data.get_temp(key()))?;
    let found = drafts.into_iter().find(|draft| draft.id == id);
    found.map(|draft| draft.text)
}

/// Remembers the text of a field drawn in this frame.
pub(super) fn keep(ui: &Ui, id: Id, typed: Typed, (rule, target): (Rule, Target)) {
    let mut drafts = take(ui.ctx());
    let before = drafts.iter().position(|draft| draft.id == id);
    let waited = before.map(|at| drafts.remove(at).unwritten);
    if waited.is_none() {
        // What was drawn before the field, such as Undo, has to hear of it.
        ui.ctx().request_repaint();
    }
    drafts.push(Draft {
        id,
        text: typed.text,
        value: typed.value,
        unwritten: typed.changed || waited == Some(true),
        rect: typed.area,
        rule,
        target,
        stepped: typed.stepped,
    });
    put(ui.ctx(), drafts);
}

/// Whether a text not yet written would change an item of this profile, and so is there
/// to be undone.
pub(crate) fn pending_undo(ctx: &Context, profile: Guid) -> bool {
    let drafts: Vec<Draft> = ctx.data(|data| data.get_temp(key())).unwrap_or_default();
    drafts.iter().any(|draft| {
        let changes = match draft.target {
            Target::Item(guid, ..) if guid == profile => {
                let value = draft.rule.accept(&draft.text);
                // Two empty boxes are the same, though `NaN` is not equal to itself.
                let same = |v: f64| v == draft.value || (v.is_nan() && draft.value.is_nan());
                value.is_some_and(|value| !same(value))
            }
            Target::Line(guid, ..) => guid == profile,
            _ => false,
        };
        draft.unwritten && changes
    })
}
