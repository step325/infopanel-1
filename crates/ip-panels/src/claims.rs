//! Which panels are spoken for, so that two drivers never take one.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(any(feature = "thermalright", feature = "thermaltake"))]
use ip_transport::DeviceInfo;

#[derive(Debug, Default)]
struct Paths {
    /// Saved by a driver, open or not.
    saved: Vec<String>,
    /// Held by an open session.
    open: Vec<String>,
}

/// Shared by every driver of a family: one clone in each of their links.
#[derive(Debug, Clone, Default)]
pub struct Claims(Arc<Mutex<Paths>>);

/// A path spoken for until this is dropped.
#[derive(Debug)]
pub(crate) struct Claim {
    claims: Claims,
    path: String,
    open: bool,
}

impl Claims {
    fn paths(&self) -> MutexGuard<'_, Paths> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn claim(&self, path: &str, open: bool) -> Claim {
        Claim {
            claims: self.clone(),
            // Windows paths do not care about case.
            path: path.to_ascii_lowercase(),
            open,
        }
    }

    /// Notes the path a driver was saved with.
    pub(crate) fn reserve(&self, path: &str) -> Claim {
        let claim = self.claim(path, false);
        self.paths().saved.push(claim.path.clone());
        claim
    }

    /// Takes a path to open it; none if another session holds it.
    pub(crate) fn hold(&self, path: &str) -> Option<Claim> {
        let path = path.to_ascii_lowercase();
        let mut paths = self.paths();
        if paths.open.contains(&path) {
            return None;
        }
        paths.open.push(path.clone());
        drop(paths);
        Some(self.claim(&path, true))
    }

    /// Which of `found` is the panel saved as `saved`, each named by `key`. A
    /// panel moved to another port has another name: it is taken if it is the
    /// only one that no driver is saved with and no session holds, and never
    /// guessed among two.
    #[cfg(any(feature = "thermalright", feature = "thermaltake"))]
    pub(crate) fn choose(
        &self,
        found: &[DeviceInfo],
        saved: &str,
        key: impl Fn(&DeviceInfo) -> String,
    ) -> Option<usize> {
        let same = |d: &DeviceInfo| key(d).eq_ignore_ascii_case(saved);
        found.iter().position(same).or_else(|| {
            let free: Vec<usize> = (0..found.len())
                .filter(|&at| !self.is_taken(&key(&found[at])))
                .collect();
            match free[..] {
                [only] => Some(only),
                _ => None,
            }
        })
    }

    /// Whether a driver is saved with the path.
    #[cfg(feature = "ms9132")]
    pub(crate) fn is_saved(&self, path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        self.paths().saved.contains(&path)
    }

    /// Whether a driver is saved with the path or a session holds it.
    #[cfg(any(feature = "thermalright", feature = "thermaltake"))]
    fn is_taken(&self, path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        let paths = self.paths();
        paths.saved.contains(&path) || paths.open.contains(&path)
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        let mut paths = self.claims.paths();
        let list = match self.open {
            true => &mut paths.open,
            false => &mut paths.saved,
        };
        if let Some(at) = list.iter().position(|path| *path == self.path) {
            list.remove(at);
        }
    }
}
