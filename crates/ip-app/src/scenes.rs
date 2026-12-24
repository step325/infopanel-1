//! What the drawing thread reads: a profile with its elements, immutable and shared.
//! Whoever changes something publishes a new one; a frame is drawn from the one it took.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use ip_editor::{ProgramRules, visible_profiles};
use ip_model::{DisplayItem, Guid, Listed, Profile, Profiles, Settings};
use ip_store::Store;

use crate::AppError;
use crate::logging::Log;
use crate::startup::{self, Mode};

const SOURCE: &str = "startup";

/// A profile and its elements, as they are drawn.
#[derive(Debug, Clone)]
pub struct Scene {
    /// Size, background, scale of the text and place of the window.
    pub profile: Profile,
    /// The elements, the first at the bottom.
    pub items: Arc<[DisplayItem]>,
}

/// The published scenes; clones share them.
#[derive(Clone, Default)]
pub(crate) struct Scenes(Arc<RwLock<HashMap<Guid, Arc<Scene>>>>);

impl Scenes {
    /// Whether nothing is published.
    pub(crate) fn is_empty(&self) -> bool {
        let scenes = self.0.read().unwrap_or_else(PoisonError::into_inner);
        scenes.is_empty()
    }

    /// Replaces the scene of its profile.
    pub(crate) fn publish(&self, scene: Scene) {
        let mut scenes = self.0.write().unwrap_or_else(PoisonError::into_inner);
        scenes.insert(scene.profile.guid, Arc::new(scene));
    }

    /// The scene of a profile as it is now.
    pub(crate) fn get(&self, profile: Guid) -> Option<Arc<Scene>> {
        let scenes = self.0.read().unwrap_or_else(PoisonError::into_inner);
        scenes.get(&profile).cloned()
    }

    /// Publishes a changed profile with the elements it had.
    pub(crate) fn change_profile(&self, profile: &Profile) {
        if let Some(scene) = self.get(profile.guid) {
            self.publish(Scene {
                profile: profile.clone(),
                items: scene.items.clone(),
            });
        }
    }
}

/// The scenes of the profiles that have a window, of which there has to be one. Which
/// ones is decided here and nowhere else: the active ones, and of those bound to a
/// program none while program-specific panels are on, since no program is watched yet.
/// A profile whose elements cannot be read is left out, so that nothing takes its place.
pub(crate) fn load_shown(
    store: &Store,
    profiles: &Profiles,
    settings: &Settings,
    log: &Log,
) -> Result<Scenes, AppError> {
    let known = profiles.profiles.iter().filter_map(Listed::known);
    let known: Vec<Profile> = known.cloned().collect();
    if !known.iter().any(|profile| profile.active) {
        return Err(AppError::NoActiveProfile);
    }
    let visible = visible_profiles(&known, None, ProgramRules::from(settings));
    let scenes = Scenes::default();
    let mut failed = None;
    for profile in known.iter().filter(|profile| profile.active) {
        let name = &profile.name;
        if !visible.contains(&profile.guid) {
            let why = "which is not watched yet";
            log.info(SOURCE, &format!("{name:?} waits for its program, {why}"));
            continue;
        }
        match startup::load_scene(store, profile, Mode::Run, log) {
            Ok(scene) => scenes.publish(scene),
            Err(error) => {
                log.error(SOURCE, &format!("{name:?} is left out: {error}"));
                failed = Some(error);
            }
        }
    }
    if scenes.is_empty() {
        return Err(failed.unwrap_or(AppError::OnlyProgramProfiles));
    }
    Ok(scenes)
}
