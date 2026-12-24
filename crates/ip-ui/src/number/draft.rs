//! What is typed and not yet in the model (see [`super::apply`] for when it gets there).

use eframe::egui::{Context, Id, Rect, Response, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, Profile, Settings};

use super::Rule;

/// Where the value of a field goes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Target {
    Profile(Guid, fn(&mut Profile, f64)),
    Item(Guid, ItemId, fn(&mut DisplayItem, f64)),
    Settings(fn(&mut Settings, f64)),
}

impl Target {
    /// The profile and the item written to.
    pub(super) fn owner(&self) -> (Option<Guid>, Option<ItemId>) {
        match self {
            Self::Profile(guid, _) => (Some(*guid), None),
            Self::Item(guid, id, _) => (Some(*guid), Some(*id)),
            Self::Settings(_) => (None, None),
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
    /// The field was on the screen in the last frame.
    pub(super) drawn: bool,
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
pub(super) fn keep(ui: &Ui, field: &Response, typed: Typed, (rule, target): (Rule, Target)) {
    let mut drafts = take(ui.ctx());
    let before = drafts.iter().position(|draft| draft.id == field.id);
    let waited = before.map(|at| drafts.remove(at).unwritten);
    if waited.is_none() {
        // What was drawn before the field, such as Undo, has to hear of it.
        ui.ctx().request_repaint();
    }
    drafts.push(Draft {
        id: field.id,
        text: typed.text,
        value: typed.value,
        unwritten: typed.changed || waited == Some(true),
        rect: field.rect,
        rule,
        target,
        drawn: true,
        stepped: typed.stepped,
    });
    put(ui.ctx(), drafts);
}

/// Whether a text not yet written would change an item of this profile, and so is there
/// to be undone.
pub(crate) fn pending_undo(ctx: &Context, profile: Guid) -> bool {
    let drafts: Vec<Draft> = ctx.data(|data| data.get_temp(key())).unwrap_or_default();
    drafts.iter().any(|draft| {
        let value = draft.rule.accept(&draft.text);
        draft.unwritten
            && matches!(draft.target, Target::Item(guid, ..) if guid == profile)
            && value.is_some_and(|value| value != draft.value)
    })
}
