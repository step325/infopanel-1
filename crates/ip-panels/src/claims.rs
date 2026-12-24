//! Which panels are spoken for, so that two drivers never take one.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(any(feature = "thermalright", feature = "thermaltake"))]
use ip_transport::DeviceInfo;

#[cfg(feature = "ms9132")]
use crate::ms9132::Ms9132Kind;

#[derive(Debug, Default)]
struct Paths {
    /// Saved by a driver, open or not.
    saved: Vec<String>,
    /// Held by an open session.
    open: Vec<String>,
    /// The panel size read on a held path.
    #[cfg(feature = "ms9132")]
    sizes: Vec<(String, (u32, u32))>,
    /// The panel of the driver that claims a path, and whether it is in use.
    #[cfg(feature = "ms9132")]
    kinds: Vec<(String, bool, Ms9132Kind)>,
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
    #[cfg(feature = "ms9132")]
    kind: Option<Ms9132Kind>,
}

#[cfg(feature = "ms9132")]
impl Claim {
    /// Notes the size the panel of a held path said.
    pub(crate) fn note_size(&self, size: (u32, u32)) {
        let mut paths = self.claims.paths();
        paths.sizes.retain(|(path, _)| *path != self.path);
        paths.sizes.push((self.path.clone(), size));
    }

    /// Notes the panel of the driver that saved the path or has it in use.
    pub(crate) fn note_kind(&mut self, kind: Ms9132Kind) {
        self.kind = Some(kind);
        let noted = (self.path.clone(), self.open, kind);
        self.claims.paths().kinds.push(noted);
    }
}

impl Claims {
    /// Whether a driver of the panel of `kind` is saved with the path.
    #[cfg(feature = "ms9132")]
    pub(crate) fn is_saved_as(&self, path: &str, kind: Ms9132Kind) -> bool {
        let noted = (path.to_ascii_lowercase(), false, kind);
        self.paths().kinds.contains(&noted)
    }

    /// Whether the path is in use by a driver of another panel than `kind`.
    #[cfg(feature = "ms9132")]
    pub(crate) fn is_used_by_another_panel(&self, path: &str, kind: Ms9132Kind) -> bool {
        let path = path.to_ascii_lowercase();
        let paths = self.paths();
        let other =
            |(held, open, by): &(String, bool, Ms9132Kind)| *open && *held == path && *by != kind;
        paths.kinds.iter().any(other)
    }

    /// The size noted by who holds the path.
    #[cfg(feature = "ms9132")]
    pub(crate) fn noted_size(&self, path: &str) -> Option<(u32, u32)> {
        let path = path.to_ascii_lowercase();
        let paths = self.paths();
        let noted = paths.sizes.iter().find(|(held, _)| *held == path);
        noted.map(|&(_, size)| size)
    }

    fn paths(&self) -> MutexGuard<'_, Paths> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn claim(&self, path: &str, open: bool) -> Claim {
        Claim {
            claims: self.clone(),
            // Windows paths do not care about case.
            path: path.to_ascii_lowercase(),
            open,
            #[cfg(feature = "ms9132")]
            kind: None,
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
        #[cfg(feature = "ms9132")]
        if self.open {
            paths.sizes.retain(|(path, _)| *path != self.path);
        }
        #[cfg(feature = "ms9132")]
        if let Some(kind) = self.kind {
            let noted = (self.path.clone(), self.open, kind);
            if let Some(at) = paths.kinds.iter().position(|other| *other == noted) {
                paths.kinds.remove(at);
            }
        }
        let list = match self.open {
            true => &mut paths.open,
            false => &mut paths.saved,
        };
        if let Some(at) = list.iter().position(|path| *path == self.path) {
            list.remove(at);
        }
    }
}
