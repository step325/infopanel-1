//! The plugins of the program: a .NET host for each plugin folder that is on, the folders
//! of the plugins and what the page shows of them.
//!
//! The hosts are children of the program and run with its rights: what they run is
//! judged first ([`Guard`]).

mod asked;
mod book;
mod catalogue;
mod events;
mod images;
mod install;
mod launcher;
mod news;
mod places;
mod shared;
mod shown;
mod start;
mod switches;
mod system;
mod workers;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ip_platform::AppFolders;
use ip_plugins::{Catalog, HostManager, PluginImages, SensorBridge};
use ip_sensors::{SensorStore, Snapshot};
use ip_store::Store;
use ip_ui::{PluginCard, PluginRow};

use crate::logging::Log;
use crate::mail::Mail;
use book::Book;
use catalogue::Listed;
pub(crate) use images::Pictures;
pub(crate) use news::News;
use news::Tell;
use places::Places;
use shared::{Shared, lock};
pub use system::{Guard, PluginSystem, Protected, SystemPlugins};
use workers::{Call, Job};

/// For all the hosts together to leave (`PluginProcessManager.cs:94-96`).
const CLOSING: Duration = Duration::from_secs(2);

/// What the plugins are started from.
pub(crate) struct Start<'a> {
    pub(crate) folders: &'a AppFolders,
    pub(crate) store: Store,
    pub(crate) sensors: Arc<SensorStore>,
    pub(crate) system: &'a dyn PluginSystem,
    pub(crate) log: Log,
    pub(crate) mail: Mail,
}

/// The plugins, running.
pub(crate) struct Plugins {
    shared: Arc<Shared>,
    files: Sender<Job>,
    calls: Sender<Call>,
    news: Receiver<News>,
    listed: Listed,
    bridge: Arc<Mutex<SensorBridge>>,
    images: Arc<PluginImages>,
}

/// The manager of the hosts, with the thread that hears them.
fn hosts(
    start: &Start<'_>,
    places: &Places,
    mut listening: events::Listening,
) -> Result<HostManager, String> {
    let folders = start.folders;
    let inner = start
        .system
        .launcher(&folders.program, &folders.host_data)?;
    let judged = launcher::Judged {
        inner,
        places: places.clone(),
    };
    let (manager, told) = HostManager::new(Arc::new(judged), start.system.timings());
    listening.said.clear();
    let run = move || listening.run(told);
    let named = thread::Builder::new().name("plugin-events".to_owned());
    named.spawn(run).map_err(|error| error.to_string())?;
    Ok(manager)
}

impl Plugins {
    /// Starts, away from the interface, the hosts of the plugins that are on.
    pub(crate) fn start(start: Start<'_>) -> Self {
        let (send, news) = channel();
        let tell = Tell {
            news: send,
            mail: start.mail.clone(),
            log: start.log.clone(),
        };
        let bridge = Arc::new(Mutex::new(SensorBridge::new(start.sensors.clone())));
        let images = Arc::new(PluginImages::new(start.system.opener()));
        let places = Places {
            program: start.folders.program.clone(),
            external: start.folders.plugins.clone(),
            protected: start.folders.protected_plugins,
            data: start.store.dir().clone(),
            hosts: start.folders.host_data.clone(),
            guard: start.system.guard(),
            root: Arc::default(),
        };
        let listening = events::Listening {
            bridge: bridge.clone(),
            images: images.clone(),
            tell: tell.clone(),
            said: Default::default(),
        };
        let shared = Arc::new(Shared {
            manager: hosts(&start, &places, listening),
            book: Mutex::new(Book::default()),
            closing: Mutex::new(false),
            places,
            store: start.store,
            catalog: Catalog::new(start.system.fetch()),
            tell,
        });
        let files = workers::files(&shared);
        let calls = workers::calls(&shared);
        // Only refused once the program is ending.
        let _ = files.send(Job::Start);
        Self {
            shared,
            files,
            calls,
            news,
            listed: Listed::default(),
            bridge,
            images,
        }
    }

    /// The pictures the plugins draw, for the renderer.
    pub(crate) fn images(&self) -> Arc<PluginImages> {
        self.images.clone()
    }

    pub(crate) fn news(&self) -> Vec<News> {
        self.news.try_iter().collect()
    }

    pub(crate) fn cards(&self) -> Vec<PluginCard> {
        let manager = self.shared.manager.as_ref().ok();
        shown::cards(&self.shared.book(), manager)
    }

    pub(crate) fn rows(&self, snapshot: &Snapshot) -> Vec<PluginRow> {
        let catalog = lock(&self.bridge).catalog();
        shown::rows(catalog, snapshot)
    }

    pub(crate) fn notes(&self) -> Vec<String> {
        self.shared.book().notes.clone()
    }

    /// Whether `file` is among the added plugins of an elevated program, where only
    /// administrators write.
    pub(crate) fn protects(&self, file: &Path) -> bool {
        let places = &self.shared.places;
        // Windows takes a path in either case.
        let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_ascii_lowercase());
        places.protected && lower(file).starts_with(lower(&places.external))
    }

    /// Stops every host within [`CLOSING`] and starts none any more: the end of the
    /// program. The suspend of the system leaves the plugins alone, as the original does
    /// (`App.xaml.cs:OnPowerChange`).
    pub(crate) fn close(&self) {
        // The program stops twice on the way out: a stuck host is waited for once.
        if std::mem::replace(&mut *lock(&self.shared.closing), true) {
            return;
        }
        if let Ok(manager) = &self.shared.manager
            && !manager.stop_all(CLOSING)
        {
            self.shared
                .tell
                .warning("some plugin hosts are still leaving");
        }
    }
}
