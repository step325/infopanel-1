//! The editing on the overlay windows (`DisplayWindow.xaml.cs:665-1101`): the wheel
//! button chooses on the window of the profile being edited, the left one drags what is
//! selected, the arrows and Delete act when let go. Every change goes through the one
//! editing session of the profile, that of the Design page, whose rules save it.

mod keyboard;
mod mouse;

use ip_editor::{EditSession, Pointer, Surface};
use ip_model::{DisplayItem, Guid};
use ip_overlay::PointerEvent;
use ip_ui::{AppState, Bounds};

use super::Program;
use crate::drawing::Marks;
use crate::session::Held;
use crate::studio::Studio;

/// The measure the drawing thread gave.
fn measure(studio: &Studio) -> impl Fn(&DisplayItem) -> Option<Bounds> + '_ {
    |item| studio.lock().measured.bounds(item)
}

/// The mouse of the overlay windows.
pub(super) struct Editing {
    pointer: Pointer,
    /// The profile whose session holds the drag.
    on: Option<Guid>,
    /// Where the pointer of the drag was last.
    last: Option<(i32, i32)>,
    /// A profile whose elements could not be opened, not tried again while it is the
    /// edited one.
    refused: Option<Guid>,
}

impl Default for Editing {
    fn default() -> Self {
        Self {
            pointer: Pointer::new(Surface::Overlay),
            on: None,
            last: None,
            refused: None,
        }
    }
}

/// The session of the profile being edited.
fn edited(state: &AppState) -> Option<(Guid, &EditSession)> {
    let guid = state.selected()?;
    state.sessions.get(&guid).map(|session| (guid, session))
}

impl Editing {
    /// What the overlay window of the edited profile shows of the editing.
    pub(super) fn marks(&self, state: &AppState) -> Option<Marks> {
        let (profile, session) = edited(state)?;
        let drawn = |id| session.node(id)?.item().base().map(|base| base.id);
        let selected = session.selected_ids().into_iter().filter_map(drawn);
        let selected: Vec<_> = selected.collect();
        let hovered = self.pointer.drop_target(session).and_then(drawn);
        if selected.is_empty() && hovered.is_none() {
            return None;
        }
        let settings = &state.settings.editor;
        let grid = settings.show_grid_lines.then(|| {
            let color = settings.grid_lines_color.clone();
            (settings.grid_lines_spacing, color)
        });
        Some(Marks {
            profile,
            selected,
            color: settings.selected_item_color.clone(),
            grid,
            hovered,
        })
    }
}

impl Program {
    /// The window of the edited profile is drawn from its session, so that a click
    /// finds the very elements that are on it.
    pub(super) fn ready_to_edit(&mut self, state: &mut AppState) {
        let Some(guid) = state.selected() else {
            return;
        };
        let windows = self.windows.as_ref();
        if !windows.is_some_and(|windows| windows.shows(guid)) || self.editing.refused == Some(guid)
        {
            return;
        }
        self.editing.refused = None;
        if let Err(error) = state.open_for_overlay(guid) {
            self.editing.refused = Some(guid);
            let why = error.to_string();
            self.failed(state, "Elements not opened for the overlay", &why);
        }
    }

    pub(super) fn pointer(
        &mut self,
        state: &mut AppState,
        window: Guid,
        event: &PointerEvent,
        held: bool,
    ) {
        let measure = measure(&self.studio);
        self.editing.mouse(state, &measure, window, event, held);
    }

    /// Ends a drag nobody will end, and tells the window thread where a press takes the
    /// elements from now on.
    pub(super) fn after_editing(&mut self, state: &mut AppState) {
        let measure = measure(&self.studio);
        let windows = self.windows.as_ref();
        let shown = |guid| windows.is_some_and(|windows| windows.shows(guid));
        self.editing.settle(state, &measure, shown);
        let held: Held =
            edited(state).map(|(guid, session)| (guid, session.selected_areas(&measure)));
        self.grip.set(held);
    }
}
