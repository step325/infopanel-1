//! What each round does to the window, and leaving for good (`MainWindow.xaml.cs:280-318`):
//! the notice is drawn, then what has to be done before the program ends is done, then
//! the window closes.

use eframe::egui::{CentralPanel, Context, Ui, ViewportCommand};

use crate::pages;
use crate::text::menu;
use crate::window::Facts;
use crate::{Backend, UiApp, hotkeys, number};

/// How far the leaving has got.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Farewell {
    #[default]
    Staying,
    /// The notice is on the screen, the cleaning is next.
    Announced,
    Done,
}

impl<B: Backend> UiApp<B> {
    /// Keeps the window as the settings and the system say.
    pub(super) fn window_round(&mut self, ctx: &Context) {
        let facts = Facts::read(ctx);
        let request = self.state.window_request.take();
        let tray = self.state.tray_available;
        self.window.overlays_shown = self.state.overlays_shown;
        let settings = &self.state.settings.ui;
        let mut commands = self.window.update(facts, settings, tray, request);
        self.leave(ctx, facts, &mut commands);
        for command in commands {
            ctx.send_viewport_cmd(command);
        }
        let settings = &mut self.state.settings;
        if self.window.remember(facts, &mut settings.ui) {
            self.state.record(crate::Change::Settings);
        }
        // Nothing is on the screen: no preview is needed.
        if facts.minimized || self.window.hidden() {
            self.state.want_no_picture();
            hotkeys::stop_listening(&self.state);
        }
        if facts.minimized {
            number::commit_all(ctx, &mut self.state);
        }
        // The original drops the selection when the window is minimized, once: a click
        // on an overlay window selects again while it stays so.
        if self.window.just_minimized() {
            pages::leave(&mut self.screen());
        }
    }

    /// Everything that has to be done before the program ends, once.
    pub(super) fn clean_up(&mut self, ctx: &Context) {
        number::commit_all(ctx, &mut self.state);
        self.tell();
        self.state.settle_autosave();
        self.backend.closing(&self.state);
        self.farewell = Farewell::Done;
    }

    /// Takes the commands of the window and holds back a close until the notice has
    /// been drawn and the cleaning done. A window that is not on the screen shows no
    /// notice: it cleans at once and closes.
    pub(super) fn leave(
        &mut self,
        ctx: &Context,
        facts: Facts,
        commands: &mut Vec<ViewportCommand>,
    ) {
        let kept = commands.contains(&ViewportCommand::CancelClose);
        match self.farewell {
            Farewell::Staying => {
                let leaving =
                    commands.contains(&ViewportCommand::Close) || facts.close_requested && !kept;
                if !leaving {
                    return;
                }
                if facts.minimized || self.window.hidden() || self.window.at_once() {
                    self.clean_up(ctx);
                    return;
                }
                commands.retain(|command| *command != ViewportCommand::Close);
                if facts.close_requested {
                    commands.push(ViewportCommand::CancelClose);
                }
                self.farewell = Farewell::Announced;
                ctx.request_repaint();
            }
            Farewell::Announced => {
                self.clean_up(ctx);
                commands.retain(|command| *command != ViewportCommand::CancelClose);
                commands.push(ViewportCommand::Close);
            }
            Farewell::Done => {
                commands.retain(|command| *command != ViewportCommand::CancelClose);
            }
        }
    }
}

/// The whole window while the program leaves.
pub(super) fn notice(ui: &mut Ui) {
    CentralPanel::default().show(ui, |ui| {
        ui.centered_and_justified(|ui| ui.heading(menu::CLEANING_UP));
    });
}
