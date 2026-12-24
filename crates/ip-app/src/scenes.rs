//! What the drawing thread reads: a profile with its elements, immutable and shared.
//! Whoever changes something publishes a new one; a frame is drawn from the one it took.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use ip_model::{DisplayItem, Guid, Profile};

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
