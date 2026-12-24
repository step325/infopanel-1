//! The interface of InfoPanel with `egui`: the main window with its side menu, the pages,
//! the notifications and the dialogs.
//!
//! The program fills an [`AppState`] and implements [`Backend`] for what belongs to the
//! system (file pickers, monitors, processes) and to the services (saving the settings,
//! starting what they switch on). [`run`] opens the window; [`UiApp`] is the same
//! interface without one, which the tests drive.
//!
//! No other crate sees a type of `egui`, and this one draws no profile: the previews
//! arrive as [`ip_frame::Frame`]s, and the size of each item is asked to
//! [`Backend::measure`].

mod app;
mod backend;
mod color;
mod dialog;
mod library;
mod number;
mod pages;
mod picture;
mod refusal;
mod state;
mod text;
mod toast;
mod widgets;
mod window;

pub use app::{UiApp, run};
pub use backend::{Backend, Change, Waker};
pub use ip_editor::{Bounds, HwInfoRow, PluginRow};
pub use state::{AppState, Notice, NoticeKind, PREVIEW_SIZE, Page, Sensors, UiError, Warning};
pub use text::GUIDE_URL;
