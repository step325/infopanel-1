//! What each entry of an archive is, decided before anything is written.

use crate::StoreError;
use crate::name::is_safe;

pub(crate) const PROFILE: &str = "Profile.xml";
pub(crate) const ITEMS: &str = "DisplayItems.xml";
const ASSETS: &str = "assets/";

/// The entries to take, by their position in the archive.
pub(crate) struct Plan {
    pub(crate) profile: usize,
    pub(crate) items: usize,
    /// Each with the name of the file to write.
    pub(crate) assets: Vec<(usize, String)>,
}

/// Whether a path, with `/` separators, is absolute, names a drive or climbs.
fn escapes(path: &str) -> bool {
    path.starts_with('/')
        || path.contains(':')
        || path
            .split('/')
            .any(|part| part.trim_end_matches(' ') == "..")
}

/// Classifies the entries as `ImportProfile` does: names without case, both separators.
/// A path that leads outside refuses the whole archive.
pub(crate) fn plan(names: &[String]) -> Result<Plan, StoreError> {
    let (mut profile, mut items) = (None, None);
    let mut assets = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let path = name.replace('\\', "/");
        let refused = || StoreError::UnsafeName(name.clone());
        if escapes(&path) {
            return Err(refused());
        }
        // A folder, which holds nothing to extract.
        if path.ends_with('/') {
            continue;
        }
        let start = path.get(..ASSETS.len());
        if path.eq_ignore_ascii_case(PROFILE) {
            profile = Some(index);
        } else if path.eq_ignore_ascii_case(ITEMS) {
            items = Some(index);
        } else if start.is_some_and(|start| start.eq_ignore_ascii_case(ASSETS)) {
            // As the program does, only the last part names the file.
            let file = path.rsplit('/').next().unwrap_or_default();
            if !is_safe(file) {
                return Err(refused());
            }
            assets.push((index, file.to_owned()));
        }
    }
    Ok(Plan {
        profile: profile.ok_or(StoreError::Incomplete(PROFILE))?,
        items: items.ok_or(StoreError::Incomplete(ITEMS))?,
        assets,
    })
}
