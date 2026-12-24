//! Assets of a listed profile that nothing mentions any more.
//!
//! The saved files are searched for the name, not only the properties known to hold one:
//! a file is kept if any element, of any type, has it as its value or at the end of a
//! path. Whatever could still be brought back counts: the file, its previous version
//! and the copy of the editor. Each is searched as it is and as this program would write
//! it, where an apostrophe, `&#39;` or a CDATA section all read the same.

use ip_model::{Guid, read_display_items, write_display_items};

use crate::aside::kept_aside;
use crate::atomic::{backup_of, read_optional};
use crate::prune::entries;
use crate::trash::{PruneReport, Trash};
use crate::{DataDir, StoreError};

/// The lower case text of every saved version of the items; `None` when one of them
/// cannot be relied on.
fn saved_texts(dir: &DataDir, profile: &Guid) -> Result<Option<Vec<String>>, StoreError> {
    let items = dir.items(profile);
    // Without the file itself nothing says that the profile shows nothing.
    if !items.is_file() || kept_aside(&items)?.is_some() {
        return Ok(None);
    }
    let mut texts = Vec::new();
    for path in [backup_of(&items), dir.autosave_items(profile), items] {
        let Some(bytes) = read_optional(&path)? else {
            continue;
        };
        let Ok(list) = read_display_items(&bytes) else {
            return Ok(None);
        };
        for form in [&bytes, &write_display_items(&list)] {
            texts.push(String::from_utf8_lossy(form).to_lowercase());
        }
    }
    Ok(Some(texts))
}

/// Whether an element holds this name, alone or at the end of a path.
fn mentioned(text: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let name = name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let starts = [">", "/", "\\"];
    starts
        .iter()
        .any(|start| text.contains(&format!("{start}{name}<")))
}

/// Moves to the trash the files of the asset folder of a profile that are not mentioned.
pub(crate) fn unused_assets(
    dir: &DataDir,
    profile: &Guid,
    trash: &Trash<'_>,
    report: &mut PruneReport,
) -> Result<(), StoreError> {
    let folder = dir.assets(profile);
    if !folder.is_dir() {
        return Ok(());
    }
    let Some(texts) = saved_texts(dir, profile)? else {
        report.assets_kept.push(*profile);
        return Ok(());
    };
    for path in entries(&folder)? {
        // A name that is not Unicode cannot be searched for, so it stays.
        let name = path.file_name().and_then(|name| name.to_str());
        let unused = name.is_some_and(|name| !texts.iter().any(|text| mentioned(text, name)));
        if unused && path.is_file() {
            trash.take(&path, report);
        }
    }
    Ok(())
}
