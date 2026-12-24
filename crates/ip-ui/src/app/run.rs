//! The window of the system.

use super::UiApp;
use crate::text::menu::APP_NAME;
use crate::window::viewport;
use crate::{AppState, Backend, UiError};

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
