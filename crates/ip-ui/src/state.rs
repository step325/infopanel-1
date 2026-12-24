//! What the interface shows and edits. The program builds it, hands it to [`crate::run`]
//! and then reaches it through [`crate::Backend::poll`].

mod access;
mod notice;
mod page;

use std::collections::HashMap;

use ip_editor::EditSession;
use ip_frame::Frame;
use ip_model::{Guid, Profiles, Settings};
use ip_store::Store;

pub use notice::{Notice, NoticeKind, UiError, Warning};
pub use page::Page;

use crate::Change;

/// The size of the preview of a profile card, in points: what the program should render
/// for [`AppState::wanted_previews`].
pub const PREVIEW_SIZE: [u32; 2] = [260, 150];

/// A request about the window, from the notification icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowRequest {
    Show,
    Exit,
}

/// The state of the program as the interface sees it.
#[derive(Debug)]
pub struct AppState {
    /// The data folder. The interface saves the list of profiles and their items; the
    /// settings are saved by the program.
    pub store: Store,
    /// The settings, edited in place.
    pub settings: Settings,
    /// The list of profiles, the unreadable ones included.
    pub profiles: Profiles,
    /// One editing session for each profile opened so far, kept for the whole run so
    /// that each keeps its history.
    pub sessions: HashMap<Guid, EditSession>,
    /// The last picture of each profile, filled by the program.
    pub previews: HashMap<Guid, Frame>,
    /// There is a notification icon, so that the window can be hidden.
    pub tray_available: bool,
    /// Version shown in the title.
    pub version: String,
    pub(crate) page: Page,
    pub(crate) selected: Option<Guid>,
    pub(crate) wanted_previews: Vec<Guid>,
    pub(crate) changes: Vec<Change>,
    pub(crate) notices: Vec<Notice>,
    pub(crate) warnings: Vec<Warning>,
    pub(crate) window_request: Option<WindowRequest>,
}

impl AppState {
    /// The state after loading. The effects of the C# program on what it reads are
    /// applied, and the first active profile, else the first, is selected.
    pub fn new(store: Store, mut settings: Settings, mut profiles: Profiles) -> Self {
        settings.normalize();
        profiles.normalize();
        let mut state = Self {
            store,
            settings,
            profiles,
            sessions: HashMap::new(),
            previews: HashMap::new(),
            tray_available: false,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            page: Page::Home,
            selected: None,
            wanted_previews: Vec::new(),
            changes: Vec::new(),
            notices: Vec::new(),
            warnings: Vec::new(),
            window_request: None,
        };
        state.selected = state.default_selection();
        state
    }
}
