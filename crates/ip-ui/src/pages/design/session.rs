//! Opening the session of the selected profile and the questions that may bring: the
//! damaged file, the automatic copy left behind. Also the warning of the glow, which is
//! drawn by the same dialogs.

use eframe::egui::Ui;
use ip_editor::{CopyOffered, EditorError};
use ip_model::Guid;

use crate::UiError;
use crate::dialog::Dialog;
use crate::pages::Screen;
use crate::text::{design as text, dialogs, properties};

fn open(screen: &mut Screen<'_>, guid: Guid) {
    match screen.state.open_session(guid) {
        Ok(()) => {}
        Err(UiError::Editor(EditorError::Damaged(_))) => {
            screen.view.dialog = Some(Dialog::DamagedItems(guid));
        }
        Err(error) => screen.fail(text::OPEN_FAILED, &error),
    }
}

/// Asks for the automatic copy left behind, once for a session. While the question is
/// open the copy is not written over.
fn offer_restore(screen: &mut Screen<'_>, guid: Guid) {
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return;
    };
    match session.offers_restore(&screen.state.store) {
        Ok(Some(which)) => {
            screen.state.autosave.held = Some(guid);
            screen.view.dialog = Some(Dialog::Restore(guid, which));
        }
        // Also after a failure of the disk, once it can be read again.
        Ok(None) => screen.state.autosave.held = None,
        Err(error) => {
            // A failure of the disk can be tried again; the copy stays as it is.
            if matches!(error, EditorError::Store(_)) {
                screen.state.autosave.held = Some(guid);
            }
            screen.fail(text::RESTORE_FAILED, &error);
        }
    }
}

/// True when the profile has its session; otherwise says why and offers to start again.
pub(super) fn prepare(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) -> bool {
    // A question of another kind is answered first.
    if screen.view.design.shown != Some(guid) && screen.view.dialog.is_none() {
        super::canvas::release(screen);
        screen.view.design.shown = Some(guid);
        screen.view.design.found = None;
        open(screen, guid);
        if screen.view.dialog.is_none() {
            offer_restore(screen, guid);
        }
    }
    if screen.state.sessions.contains_key(&guid) {
        return true;
    }
    // Not yet opened, behind another question: there is nothing to say.
    if screen.view.design.shown != Some(guid) {
        return false;
    }
    ui.label(text::DAMAGED_PAGE);
    if ui.button(text::START_EMPTY).clicked() {
        start_again(screen, guid);
    }
    false
}

/// An empty list in the place of the damaged one. The page then looks at the session as
/// at any other, so that a copy left behind is offered before changes write over it.
fn start_again(screen: &mut Screen<'_>, guid: Guid) {
    screen.state.start_empty_session(guid);
    screen.view.design.shown = None;
}

/// The question about the automatic copy; true while it has no answer.
pub(crate) fn restore_question(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    guid: Guid,
    which: CopyOffered,
) -> bool {
    ui.heading(text::RESTORE_TITLE);
    ui.label(match which {
        CopyOffered::Latest => text::RESTORE_LATEST,
        CopyOffered::Previous => text::RESTORE_PREVIOUS,
    });
    let (restore, discard) = ui
        .horizontal(|ui| {
            let restore = ui.button(text::RESTORE).clicked();
            (restore, ui.button(text::DISCARD).clicked())
        })
        .inner;
    if !(restore || discard) {
        return true;
    }
    screen.state.settle_autosave();
    let store = &screen.state.store;
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return false;
    };
    let done = if restore {
        session.restore_autosave(store).map(|_| ())
    } else {
        session.discard_autosave(store)
    };
    screen.state.autosave.held = None;
    if let Err(error) = done {
        screen.fail(text::RESTORE_FAILED, &error);
    }
    false
}

/// The question about a damaged file of items; true while it has no answer.
pub(crate) fn damaged_question(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) -> bool {
    ui.heading(text::DAMAGED_TITLE);
    ui.label(text::DAMAGED_MESSAGE);
    let (start, cancel) = ui
        .horizontal(|ui| {
            let start = ui.button(text::START_EMPTY).clicked();
            (start, ui.button(dialogs::CANCEL).clicked())
        })
        .inner;
    if start {
        start_again(screen, guid);
    }
    !(start || cancel)
}

/// The warning shown when the glow of a text is switched on.
pub(crate) fn glow_question(ui: &mut Ui, screen: &mut Screen<'_>, silence: &mut bool) -> bool {
    ui.heading(properties::GLOW_TITLE);
    ui.label(properties::GLOW_WARNING);
    ui.checkbox(silence, properties::GLOW_SILENCE);
    let done = ui.button(dialogs::OK).clicked();
    if done {
        screen.view.design.glow_silenced |= *silence;
    }
    !done
}
