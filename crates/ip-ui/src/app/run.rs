//! The window of the system.

use eframe::egui::ViewportBuilder;
use eframe::{EventLoopBuilderHook, NativeOptions};

use super::UiApp;
use crate::text::menu::APP_NAME;
use crate::window::viewport;
use crate::{AppState, Backend, UiError};

fn native_options(window: ViewportBuilder, hook: Option<EventLoopBuilderHook>) -> NativeOptions {
    NativeOptions {
        viewport: window,
        event_loop_builder: hook,
        ..NativeOptions::default()
    }
}

/// Opens the window and returns when it is closed for good.
///
/// `event_loop` configures the event loop before it exists. On Windows the program gives
/// one that calls `EventLoopBuilderExtWindows::with_msg_hook` of `winit` (the version
/// `eframe` uses), so that [`Backend::take_pressed_key`] can answer: see there what the
/// hook does. Without it a hotkey is captured from what `egui` says alone.
pub fn run<B: Backend + 'static>(
    state: AppState,
    backend: B,
    event_loop: Option<EventLoopBuilderHook>,
) -> Result<(), UiError> {
    let options = native_options(viewport(&state), event_loop);
    let app = move |_: &eframe::CreationContext<'_>| {
        let app: Box<dyn eframe::App> = Box::new(UiApp::new(state, backend));
        Ok(app)
    };
    eframe::run_native(APP_NAME, options, Box::new(app)).map_err(|error| UiError::Window {
        reason: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use eframe::egui::ViewportBuilder;

    use super::native_options;

    /// Without it the program has no way to see the messages of the window.
    #[test]
    fn the_hook_of_the_event_loop_reaches_eframe() {
        let options = native_options(ViewportBuilder::default(), Some(Box::new(|_| {})));
        assert!(options.event_loop_builder.is_some());
    }
}
