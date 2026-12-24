//! What is handed to the drawing thread: the profile as it is in the list, with the
//! elements of its editing session when there is one, else those of its file. A change
//! of the editor arrives without the file being read again (CFG-35).

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ip_editor::{EditSession, same_value};
use ip_model::{DisplayItem, GaugeImage, Guid, ImageProperties, ImageType, Profile};
use ip_store::Store;
use ip_ui::Warning;

use crate::logging::Log;
use crate::scenes::{Scene, Scenes};
use crate::startup::{self, Mode};

const SOURCE: &str = "startup";

/// The elements of a file as read in a mode; `None` where they cannot be read.
type FromFile = (Mode, Option<Arc<[DisplayItem]>>);

/// The publisher of the scenes.
pub(crate) struct Publisher {
    pub(crate) scenes: Scenes,
    /// The elements of the profiles without a session.
    loaded: HashMap<Guid, FromFile>,
    /// The `assets` folder of the data folder.
    assets: PathBuf,
    log: Log,
    /// What the user is to be told of the elements read, not taken yet.
    warnings: Vec<Warning>,
}

/// The picture or video an element names, as the renderer knows it.
fn source(image: &ImageProperties, assets: &Path) -> Option<String> {
    let web = matches!(image.image_type, ImageType::Url | ImageType::Rtsp);
    let written = match image.image_type {
        ImageType::Rtsp => &image.rtsp_url,
        ImageType::Url => &image.http_url,
        _ => &image.file_path,
    };
    let written = written.as_deref().filter(|written| !written.is_empty())?;
    Some(if !web && image.relative_path {
        assets.join(written).to_string_lossy().into_owned()
    } else {
        written.to_owned()
    })
}

/// Those of all the elements, groups and gauges included.
fn sources(items: &[DisplayItem], assets: &Path, found: &mut HashSet<String>) {
    for item in items {
        match item {
            DisplayItem::Group(group) => sources(&group.items, assets, found),
            DisplayItem::Image(it) => found.extend(source(&it.image, assets)),
            DisplayItem::SensorImage(it) => found.extend(source(&it.image, assets)),
            DisplayItem::Gauge(it) => {
                let images = it.images.iter().filter_map(|image| match image {
                    GaugeImage::Image(image) => source(&image.image, assets),
                    GaugeImage::Opaque(_) => None,
                });
                found.extend(images);
            }
            _ => {}
        }
    }
}

impl Publisher {
    pub(crate) fn new(assets: PathBuf, log: Log) -> Self {
        Self {
            scenes: Scenes::default(),
            loaded: HashMap::new(),
            assets,
            log,
            warnings: Vec::new(),
        }
    }

    fn read(
        store: &Store,
        profile: &Profile,
        mode: Mode,
        log: &Log,
        warnings: &mut Vec<Warning>,
    ) -> Option<Arc<[DisplayItem]>> {
        let found = startup::scene_telling(store, profile, mode, log, warnings);
        let failed = |error: &crate::AppError| {
            log.error(SOURCE, &format!("{:?} is left out: {error}", profile.name));
        };
        found.inspect_err(failed).ok().map(|scene| scene.items)
    }

    /// The elements of the file of `profile`, read once. A window reads them again
    /// after a reading that only looked, which neither restores a damaged file nor
    /// tells the user of it.
    fn file_items(
        &mut self,
        store: &Store,
        profile: &Profile,
        mode: Mode,
    ) -> Option<Arc<[DisplayItem]>> {
        if let Some((read_as, items)) = self.loaded.get(&profile.guid)
            && (*read_as == Mode::Run || mode == Mode::Tool)
        {
            return items.clone();
        }
        let items = Self::read(store, profile, mode, &self.log, &mut self.warnings);
        self.loaded.insert(profile.guid, (mode, items.clone()));
        items
    }

    /// Publishes `profile` if it or its elements changed. Gives the pictures that the
    /// new list names and the old one did not: a file taken before under the same name
    /// is to be read again (03-54). `mode` says what may be done to a damaged file.
    pub(crate) fn publish(
        &mut self,
        store: &Store,
        session: Option<&EditSession>,
        profile: &Profile,
        mode: Mode,
    ) -> Vec<String> {
        let guid = profile.guid;
        let items = match session {
            Some(session) => {
                self.loaded.remove(&guid);
                Some(session.items())
            }
            None => self.file_items(store, profile, mode),
        };
        let Some(items) = items else {
            return Vec::new();
        };
        let old = self.scenes.get(guid);
        let same =
            |old: &Arc<Scene>| Arc::ptr_eq(&old.items, &items) && same_value(&old.profile, profile);
        if old.as_ref().is_some_and(same) {
            return Vec::new();
        }
        let changed = old.filter(|old| !Arc::ptr_eq(&old.items, &items));
        let stale = changed.map(|old| {
            let folder = self.assets.join(guid.to_string());
            let (mut before, mut after) = (HashSet::new(), HashSet::new());
            sources(&old.items, &folder, &mut before);
            sources(&items, &folder, &mut after);
            after.difference(&before).cloned().collect()
        });
        self.scenes.publish(Scene {
            profile: profile.clone(),
            items,
        });
        stale.unwrap_or_default()
    }

    /// What the reading of elements found wrong since the last call.
    pub(crate) fn take_warnings(&mut self) -> Vec<Warning> {
        std::mem::take(&mut self.warnings)
    }

    /// The file of the elements of a profile was rewritten: it is read again.
    pub(crate) fn forget(&mut self, profile: Guid) {
        self.loaded.remove(&profile);
    }

    /// Drops what is known of the profiles that are not in the list any more.
    pub(crate) fn retain(&mut self, known: &HashSet<Guid>) {
        self.loaded.retain(|profile, _| known.contains(profile));
        self.scenes.retain(known);
    }
}
