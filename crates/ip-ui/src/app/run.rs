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
/// `eframe` uses), so that [`Backend::take_pressed_key`] can answer. Without it a hotkey
/// is captured from what `egui` says alone.
///
/// The rule of the hook, for every message it is given:
///
/// 1. `message`, `wParam` and `lParam` go to `ip_platform::pressed_from_message`; with no
///    press, return `false`.
/// 2. A press goes at the back of the queue of [`Backend::take_pressed_key`], the oldest
///    dropped beyond a few.
/// 3. If [`AppState::hotkey_listening`] (taken before this call) is true and
///    `ip_platform::is_system_chord` says so of the press (F4 or Space with Alt and
///    anything else, F10 alone or with Shift), wake the interface ([`crate::Waker::wake`],
///    as `egui` will not see the message) and return `true`: Alt+F4 is then captured
///    instead of closing the window.
/// 4. Otherwise return `false`.
///
/// If the program has other windows on the same event loop, the hook looks at the `hwnd`
/// of the message and does all this for the window of the interface alone.
///
/// What the program needs for it: reading the `MSG` takes `unsafe`, so the hook belongs
/// to the Windows module of the program; `eframe` does not re-export `winit`, so the
/// program declares `winit` 0.30 as a direct dependency and adds it to the licenses of
/// the About page.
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
