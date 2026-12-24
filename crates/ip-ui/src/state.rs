//! What the interface shows and edits. The program builds it, hands it to [`crate::run`]
//! and then reaches it through [`crate::Backend::poll`].

mod access;
mod autosave;
mod catalog;
mod design;
mod discovery;
mod hotkeys;
mod notice;
mod page;
mod panels;
mod plugins;
mod request;
mod sensors;
mod thumbnails;
mod updates;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::SystemTime;

use ip_dotnet::{Culture, DateTimeCulture};
use ip_editor::{EditSession, MoveStep};
use ip_frame::Frame;
use ip_model::{Guid, Profiles, Settings};
use ip_sensors::pawnio;
use ip_store::Store;

pub use notice::{Notice, NoticeKind, UiError, Warning};
pub use page::Page;
pub(crate) use panels::PanelChoice;
pub use panels::{
    FoundPanel, PanelFamily, PanelKey, PanelModelInfo, PanelProblem, PanelStatus, Panels,
};
pub(crate) use plugins::Loading;
pub use plugins::{PluginCard, PluginReplacement, PluginRequest, Plugins};
pub use request::Request;
pub use sensors::Sensors;
pub use thumbnails::{PictureSource, Thumbnail};

pub(crate) use autosave::Saved;
use autosave::Writer;
use hotkeys::Hotkeys;

use crate::Change;

/// The size of the preview of a profile card, in points: what the program should render
/// for [`AppState::wanted_previews`].
pub const PREVIEW_SIZE: [u32; 2] = [260, 150];

/// A request about the window, from the notification icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowRequest {
    Show,
    Exit,
    /// Exit with no notice first: the system does not wait.
    Leave,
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
    /// The picture of a profile at its own size, for the canvas of the Design page,
    /// filled by the program.
    pub canvas: HashMap<Guid, Frame>,
    /// The pictures of the property panels, filled by the program for
    /// [`AppState::wanted_thumbnails`]. The program also removes what is no longer
    /// wanted: the interface frees the texture of a picture once it is gone from here.
    pub thumbnails: HashMap<Thumbnail, Frame>,
    /// The step of the arrows and of the drags, the same for every profile and for the
    /// overlay windows. It is not saved.
    pub move_step: MoveStep,
    /// What the sensor sources publish, for the trees of the Design page.
    pub sensors: Sensors,
    /// The state of the USB panels.
    pub panels: Panels,
    /// The plugins and their catalogue.
    pub plugins: Plugins,
    /// How the user's system writes dates and times.
    pub dates: DateTimeCulture,
    /// How the user's system writes numbers.
    pub numbers: Culture,
    /// There is a notification icon, so that the window can be hidden.
    pub tray_available: bool,
    /// Some profile has its overlay window open, as the program says: without a
    /// notification icon, closing the main window then only minimizes it.
    pub overlays_shown: bool,
    /// Why no video can be played on this computer, once the program has found it out:
    /// said beside each item that names a video.
    pub videos_unavailable: Option<String>,
    /// The driver the program found missing or too old at its start, still to be asked
    /// about.
    pub driver_missing: Option<pawnio::Status>,
    /// Version shown in the title.
    pub version: String,
    /// When the process started: the Logs page shows what was written since then, or
    /// all of the newest log while it is not said.
    pub started: Option<SystemTime>,
    pub(crate) hotkeys: Hotkeys,
    pub(crate) listening: Arc<AtomicBool>,
    pub(crate) page: Page,
    pub(crate) selected: Option<Guid>,
    pub(crate) wanted_previews: Vec<Guid>,
    pub(crate) wanted_canvas: Option<Guid>,
    pub(crate) wanted_thumbnails: Vec<Thumbnail>,
    pub(crate) autosave: Writer,
    /// When each profile was last saved, as the Design page says it.
    pub(crate) saved: HashMap<Guid, Saved>,
    pub(crate) changes: Vec<Change>,
    pub(crate) requests: Vec<Request>,
    pub(crate) updates: updates::Updates,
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
            canvas: HashMap::new(),
            thumbnails: HashMap::new(),
            move_step: MoveStep::default(),
            sensors: Sensors::default(),
            panels: Panels::default(),
            plugins: Plugins::default(),
            dates: DateTimeCulture::INVARIANT,
            numbers: Culture::INVARIANT,
            tray_available: false,
            overlays_shown: false,
            videos_unavailable: None,
            driver_missing: None,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            started: None,
            hotkeys: Hotkeys::default(),
            listening: Arc::default(),
            page: Page::Home,
            selected: None,
            wanted_previews: Vec::new(),
            wanted_canvas: None,
            wanted_thumbnails: Vec::new(),
            autosave: Writer::default(),
            saved: HashMap::new(),
            changes: Vec::new(),
            requests: Vec::new(),
            updates: Default::default(),
            notices: Vec::new(),
            warnings: Vec::new(),
            window_request: None,
        };
        state.selected = state.default_selection();
        state
    }
}
