//! The questions to the catalogue, each on a thread of its own.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use ip_plugins::RegistryEntry;

use super::news::News;
use super::shared::{Shared, lock};

/// The plugins of the last registry read, by repository.
#[derive(Clone, Default)]
pub(super) struct Listed(Arc<Mutex<BTreeMap<String, RegistryEntry>>>);

fn ask(shared: &Arc<Shared>, question: impl FnOnce(&Shared) -> News + Send + 'static) {
    let asking = shared.clone();
    let run = move || {
        let answer = question(&asking);
        asking.tell.send(answer);
    };
    if let Err(error) = thread::Builder::new().spawn(run) {
        shared.tell.error("Plugins", &error.to_string());
    }
}

impl Listed {
    /// Reads `plugins.json`.
    pub(super) fn load(&self, shared: &Arc<Shared>) {
        let listed = self.clone();
        ask(shared, move |shared| {
            let registry = shared.catalog.registry();
            News::Catalog(match registry {
                Ok(registry) => {
                    let entries = registry.entries().to_vec();
                    let named = entries.iter().map(|e| (e.repo.clone(), e.clone()));
                    *lock(&listed.0) = named.collect();
                    Ok(entries)
                }
                Err(error) => {
                    shared.tell.warning(&format!("plugin catalogue: {error}"));
                    Err(error.to_string())
                }
            })
        });
    }

    /// Reads the releases of one plugin of the registry.
    pub(super) fn releases(&self, shared: &Arc<Shared>, repo: String) {
        let entry = lock(&self.0).get(&repo).cloned();
        ask(shared, move |shared| {
            let found = match entry {
                Some(entry) => shared
                    .catalog
                    .releases(&entry, Instant::now())
                    .map_err(|error| error.to_string()),
                None => Err("This plugin is not in the catalogue.".to_owned()),
            };
            News::Releases(repo, found)
        });
    }
}
