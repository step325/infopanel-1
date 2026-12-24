//! Which panels are spoken for, so that two drivers never take one.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct Paths {
    /// Saved by a driver, open or not.
    saved: Vec<String>,
    /// Held by an open session.
    open: Vec<String>,
}

/// Shared by every Thermalright driver: one clone in each of their
/// [`super::ThermalrightLinks`].
#[derive(Debug, Clone, Default)]
pub struct Claims(Arc<Mutex<Paths>>);

/// A path spoken for until this is dropped.
#[derive(Debug)]
pub(super) struct Claim {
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
    pub(super) fn reserve(&self, path: &str) -> Claim {
        let claim = self.claim(path, false);
        self.paths().saved.push(claim.path.clone());
        claim
    }

    /// Takes a path to open it; none if another session holds it.
    pub(super) fn hold(&self, path: &str) -> Option<Claim> {
        let path = path.to_ascii_lowercase();
        let mut paths = self.paths();
        if paths.open.contains(&path) {
            return None;
        }
        paths.open.push(path.clone());
        drop(paths);
        Some(self.claim(&path, true))
    }

    /// Whether a driver is saved with the path or a session holds it.
    pub(super) fn is_taken(&self, path: &str) -> bool {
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
