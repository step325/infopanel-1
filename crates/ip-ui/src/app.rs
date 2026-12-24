//! The application: one round asks the program for news, keeps the window as the
//! settings say, draws the page and tells what changed.

mod frames;
mod menu;
mod view;

use std::time::Instant;

use eframe::egui::{CentralPanel, Context, RawInput, Theme, Ui};
use ip_model::Guid;

pub(crate) use view::View;

use crate::pages::{self, Screen};
use crate::state::AppState;
use crate::text::menu::APP_NAME;
use crate::window::{Facts, Window, viewport};
use crate::{Backend, Page, UiError, Waker, dialog, number};

/// The interface over a state and a backend.
pub struct UiApp<B> {
    state: AppState,
    backend: B,
    view: View,
    window: Window,
    /// Set by the first round.
    context: Option<Context>,
    /// The page and the profile of the last frame drawn.
    drawn: (Page, Option<Guid>),
    frames: frames::Frames,
}

/// A scale the window stays usable at, whatever the file says.
fn zoom(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(0.5, 3.0)
    } else {
        1.0
    }
}

impl<B: Backend> UiApp<B> {
    /// The interface, not yet on a window.
    pub fn new(state: AppState, backend: B) -> Self {
        Self {
            state,
            backend,
            view: View::default(),
            window: Window::default(),
            context: None,
            drawn: Default::default(),
            frames: Default::default(),
        }
    }

    /// The state shown.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// The state, to be changed from outside.
    pub fn state_mut(&mut self) -> &mut AppState {
        &mut self.state
    }

    /// The backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// The backend, to be changed from outside.
    pub fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    fn screen(&mut self) -> Screen<'_> {
        Screen {
            state: &mut self.state,
            view: &mut self.view,
            backend: &mut self.backend,
        }
    }

    fn window_round(&mut self, ctx: &Context) {
        let facts = Facts::read(ctx);
        let request = self.state.window_request.take();
        let tray = self.state.tray_available;
        let settings = &mut self.state.settings;
        for command in self.window.update(facts, &settings.ui, tray, request) {
            ctx.send_viewport_cmd(command);
        }
        if self.window.remember(facts, &mut settings.ui) {
            self.state.record(crate::Change::Settings);
        }
        // Nothing is on the screen: no preview is needed.
        if facts.minimized || self.window.hidden() {
            self.state.wanted_previews.clear();
            self.state.wanted_canvas = None;
        }
        // The original drops the selection when the window is minimized.
        if facts.minimized {
            number::commit_all(ctx, &mut self.state);
            pages::leave(&mut self.screen());
        }
    }

    /// Everything of a round that does not draw; it also runs while the window is
    /// hidden.
    pub fn logic(&mut self, ctx: &Context) {
        if self.context.replace(ctx.clone()).is_none() {
            // The scale is the one of the settings, not of Ctrl +.
            ctx.options_mut(|options| options.zoom_with_keyboard = false);
            self.backend.started(Waker(ctx.clone()));
        }
        self.backend.poll(&mut self.state);
        let theme = match self.state.settings.ui.app_theme {
            1 => Theme::Dark,
            _ => Theme::Light,
        };
        ctx.set_theme(theme);
        ctx.set_zoom_factor(zoom(self.state.settings.ui.ui_scale));
        self.window_round(ctx);
        if let Some(wait) = self.state.autosave_round(Instant::now()) {
            ctx.request_repaint_after(wait);
        }
        self.tell();
    }

    fn tell(&mut self) {
        for change in self.state.take_changes() {
            self.backend.changed(&self.state, change);
        }
    }

    /// Draws the window.
    pub fn show(&mut self, ui: &mut Ui) {
        self.state.wanted_previews.clear();
        self.state.wanted_canvas = None;
        let ctx = ui.ctx().clone();
        number::before_drawing(&ctx, &mut self.state, self.drawn);
        menu::show(ui, &mut self.state);
        let mut screen = self.screen();
        if screen.state.page() != Page::Design && screen.view.design.shown.is_some() {
            pages::leave(&mut screen);
        }
        screen.view.enter(screen.state.page(), screen.backend);
        CentralPanel::default().show(ui, |ui| pages::show(ui, &mut screen));
        dialog::show(ui.ctx(), &mut screen);
        let fresh = std::mem::take(&mut screen.state.notices);
        screen.view.toasts.show(ui.ctx(), fresh);
        number::after_drawing(&ctx, &mut self.state);
        self.drawn = (self.state.page(), self.state.selected());
        // A change made while drawing shows from the next frame.
        self.frames.drawn(&ctx);
        if !self.state.changes.is_empty() {
            ui.ctx().request_repaint();
        }
        self.tell();
    }
}

impl<B: Backend> eframe::App for UiApp<B> {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        UiApp::logic(self, ctx);
    }

    fn raw_input_hook(&mut self, _ctx: &Context, raw_input: &mut RawInput) {
        self.frames.feed(&mut raw_input.events);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(ctx) = self.context.take() {
            number::commit_all(&ctx, &mut self.state);
            self.tell();
        }
        self.state.settle_autosave();
        self.backend.closing(&self.state);
    }
}

/// Opens the window and returns when it is closed for good.
pub fn run<B: Backend + 'static>(state: AppState, backend: B) -> Result<(), UiError> {
    let options = eframe::NativeOptions {
        viewport: viewport(&state),
        ..eframe::NativeOptions::default()
    };
    let app = move |_: &eframe::CreationContext<'_>| {
        let app: Box<dyn eframe::App> = Box::new(UiApp::new(state, backend));
        Ok(app)
    };
    eframe::run_native(APP_NAME, options, Box::new(app)).map_err(|error| UiError::Window {
        reason: error.to_string(),
    })
}
