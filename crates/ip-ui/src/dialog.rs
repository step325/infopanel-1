//! The dialogs drawn over the window, one at a time.

mod plugins;
pub(crate) mod processes;

use eframe::egui::{Context, Id, Modal, Ui};
use ip_editor::CopyOffered;
use ip_model::Guid;
use ip_sensors::pawnio;

use crate::pages::{self, Screen};
use crate::text::{dialogs as text, profiles};
use crate::{Notice, PluginReplacement, Warning};

use processes::{Picked, Picker, append};

/// The dialog that is open.
pub(crate) enum Dialog {
    Delete(Guid),
    Processes(Picker),
    Warning(Warning),
    PawnIo(pawnio::Status),
    /// The automatic copy of a profile can be restored.
    Restore(Guid, CopyOffered),
    /// The items of a profile cannot be read.
    DamagedItems(Guid),
    /// The glow costs; the box silences the warning.
    Glow(bool),
    /// A plugin of the user is to be removed.
    Uninstall {
        key: String,
        name: String,
    },
    /// An install would write over another plugin.
    Replace(Box<PluginReplacement>),
}

/// The buttons of a question; `Some(true)` for yes, `Some(false)` for no.
fn question(ui: &mut Ui, yes: &str, no: &str) -> Option<bool> {
    let mut answer = None;
    ui.horizontal(|ui| {
        if ui.button(yes).clicked() {
            answer = Some(true);
        }
        if ui.button(no).clicked() {
            answer = Some(false);
        }
    });
    answer
}

fn delete(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) -> bool {
    ui.heading(profiles::DELETE_TITLE);
    ui.label(profiles::DELETE_MESSAGE);
    let answer = question(ui, profiles::DELETE, text::CANCEL);
    if answer == Some(true) {
        match screen.state.delete_profile(guid) {
            // As the original: the properties close with their profile.
            Ok(()) => screen.view.detail_open = false,
            Err(error) => screen.fail(profiles::CANNOT_DELETE, &error),
        }
    }
    answer.is_none()
}

fn warning(ui: &mut Ui, screen: &mut Screen<'_>, warning: &Warning) -> bool {
    ui.heading(text::WARNING_TITLE);
    ui.label(warning.message());
    let answer = match warning {
        Warning::DamagedList(_) => question(ui, text::DISMISS, text::KEEP),
        _ => ui.button(text::OK).clicked().then_some(false),
    };
    if answer == Some(true)
        && let Err(error) = screen.state.dismiss_damaged_list()
    {
        screen.fail(text::SAVE_FAILED, &error);
    }
    answer.is_none()
}

fn pawnio_dialog(ui: &mut Ui, screen: &mut Screen<'_>, status: pawnio::Status) -> bool {
    ui.heading(text::PAWNIO_TITLE);
    ui.label(text::pawnio_missing(status));
    let answer = question(ui, text::PAWNIO_DOWNLOAD, text::CANCEL);
    if answer == Some(true) {
        screen.backend.open_link(pawnio::DOWNLOAD_PAGE);
    }
    answer.is_none()
}

fn add_trigger(screen: &mut Screen<'_>, guid: Guid, process: &str) {
    let Some(profile) = screen.state.profile_mut(&guid) else {
        return;
    };
    let triggers = append(profile.trigger_process_names.as_deref(), process);
    profile.trigger_process_names = Some(triggers);
    let (name, changed) = (profile.name.clone(), profile.clone());
    screen.state.apply_profile(changed);
    let message = profiles::added_trigger(process, &name);
    screen
        .state
        .notify(Notice::success(profiles::TRIGGER_TITLE, message));
}

fn picker(ui: &mut Ui, screen: &mut Screen<'_>, picker: &mut Picker) -> bool {
    match picker.show(ui) {
        Picked::Open => true,
        Picked::Cancelled => false,
        Picked::Process(name) => {
            add_trigger(screen, picker.profile, &name);
            false
        }
    }
}

/// Draws the open dialog; with none open, takes the next warning.
pub(crate) fn show(ctx: &Context, screen: &mut Screen<'_>) {
    let next = || {
        let warning = screen.state.warnings.first().cloned().map(Dialog::Warning);
        let mut replace = || screen.state.plugins.replacement.take();
        warning
            .or_else(|| screen.state.driver_missing.take().map(Dialog::PawnIo))
            .or_else(|| replace().map(|asked| Dialog::Replace(Box::new(asked))))
    };
    let Some(mut dialog) = screen.view.dialog.take().or_else(next) else {
        return;
    };
    let response = Modal::new(Id::unique("dialog")).show(ctx, |ui| {
        ui.set_max_width(460.0);
        match &mut dialog {
            Dialog::Delete(guid) => delete(ui, screen, *guid),
            Dialog::Processes(open) => picker(ui, screen, open),
            Dialog::Warning(shown) => warning(ui, screen, shown),
            Dialog::PawnIo(status) => pawnio_dialog(ui, screen, *status),
            Dialog::Restore(guid, which) => pages::restore_question(ui, screen, *guid, *which),
            Dialog::DamagedItems(guid) => pages::damaged_question(ui, screen, *guid),
            Dialog::Glow(silence) => pages::glow_question(ui, screen, silence),
            Dialog::Uninstall { key, name } => plugins::uninstall(ui, screen, key, name),
            Dialog::Replace(asked) => plugins::replace(ui, screen, asked),
        }
    });
    // Escape and a click outside answer "no", except where "no" deletes something.
    let dismissed = response.should_close() && !matches!(dialog, Dialog::Restore(..));
    if response.inner && !dismissed {
        screen.view.dialog = Some(dialog);
        return;
    }
    if matches!(dialog, Dialog::Warning(_)) && !screen.state.warnings.is_empty() {
        screen.state.warnings.remove(0);
        // The next one is drawn in the following frame.
        ctx.request_repaint();
    }
}
