//! Asking for the registry and for the releases, sparingly.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{CatalogError, Fetch, Registry, RegistryEntry, Release, Response, parse_releases};

/// The registry file of the repository this one is forked from.
pub const REGISTRY_URL: &str =
    "https://raw.githubusercontent.com/emaspa/infopanel-1/HEAD/plugins.json";
const API: &str = "https://api.github.com/repos";
/// An answer in JSON is far below this.
const MAX_ANSWER: u64 = 8 * 1024 * 1024;
/// GitHub allows 60 questions an hour without an account; the original catalogue syncs
/// once an hour too.
const FRESH: Duration = Duration::from_secs(3600);

/// The catalogue, with the releases it has already asked for.
pub struct Catalog {
    pub(super) fetch: Arc<dyn Fetch>,
    releases: Mutex<BTreeMap<String, (Instant, Vec<Release>)>>,
}

impl Catalog {
    /// A catalogue that reaches the network through `fetch`.
    pub fn new(fetch: Arc<dyn Fetch>) -> Self {
        Self {
            fetch,
            releases: Mutex::default(),
        }
    }

    /// Downloads the list of plugins.
    pub fn registry(&self) -> Result<Registry, CatalogError> {
        let answer = self.fetch.get(REGISTRY_URL, MAX_ANSWER)?;
        Registry::parse(&body_of(answer)?)
    }

    /// The releases of one plugin, the last twenty, kept for an hour from `now`. Ask for
    /// those the user looks at or has installed, not for the whole registry at once.
    pub fn releases(
        &self,
        entry: &RegistryEntry,
        now: Instant,
    ) -> Result<Vec<Release>, CatalogError> {
        let cache = || self.releases.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((asked, releases)) = cache().get(&entry.repo)
            && now.saturating_duration_since(*asked) < FRESH
        {
            return Ok(releases.clone());
        }
        let url = format!("{API}/{}/releases?per_page=20", entry.repo);
        let answer = self.fetch.get(&url, MAX_ANSWER)?;
        let releases = parse_releases(&body_of(answer)?)?;
        cache().insert(entry.repo.clone(), (now, releases.clone()));
        Ok(releases)
    }
}

/// The body of a successful answer.
pub(super) fn body_of(answer: Response) -> Result<Vec<u8>, CatalogError> {
    match answer.status {
        200 => Ok(answer.body),
        404 => Err(CatalogError::NotFound),
        403 | 429 if answer.rate_remaining == Some(0) || answer.status == 429 => {
            Err(CatalogError::RateLimited {
                reset: answer.rate_reset,
            })
        }
        status => Err(CatalogError::Status(status)),
    }
}
