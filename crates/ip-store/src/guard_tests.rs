//! The rule over a disk made up, where a link can appear at the very moment wanted.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use super::{Entry, entry, folders, levels};
use crate::StoreError;

/// A disk on which making a folder puts there whatever `becomes` says.
#[derive(Default)]
struct Fake {
    there: RefCell<BTreeMap<PathBuf, Entry>>,
    becomes: BTreeMap<PathBuf, (Entry, Option<io::ErrorKind>)>,
}

impl Fake {
    fn walk(&self, path: &str) -> Result<bool, StoreError> {
        let steps = levels(Path::new("/data"), Path::new(path)).unwrap();
        let look = |at: &Path| {
            let found = self.there.borrow().get(at).copied();
            Ok(found.unwrap_or(Entry::Nothing))
        };
        let make = |at: &Path| {
            let plain = (Entry::Folder, None);
            let (kind, error) = self.becomes.get(at).copied().unwrap_or(plain);
            self.there.borrow_mut().insert(at.to_path_buf(), kind);
            error.map_or(Ok(()), |kind| Err(kind.into()))
        };
        folders(&steps, &look, Some(&make))
    }

    fn made(&self) -> Vec<PathBuf> {
        self.there.borrow().keys().cloned().collect()
    }
}

fn refused_at(result: Result<bool, StoreError>) -> PathBuf {
    match result {
        Err(StoreError::LinkInTheWay(path)) => path,
        other => panic!("{other:?}"),
    }
}

#[test]
fn folders_are_made_one_level_at_a_time() {
    let disk = Fake::default();
    assert!(disk.walk("/data/assets/g").unwrap());
    let wanted = ["/data", "/data/assets", "/data/assets/g"];
    assert_eq!(disk.made(), wanted.map(PathBuf::from));
}

/// What is made is looked at again, and nothing is made below what is refused.
#[test]
fn a_link_that_appears_half_way_stops_the_making() {
    for (kind, error) in [
        (Entry::Barred, None),
        (Entry::Barred, Some(io::ErrorKind::AlreadyExists)),
        (Entry::File, Some(io::ErrorKind::AlreadyExists)),
        // Made, and gone again before the look.
        (Entry::Nothing, None),
    ] {
        let becomes = BTreeMap::from([(PathBuf::from("/data/assets"), (kind, error))]);
        let disk = Fake {
            becomes,
            ..Fake::default()
        };
        let at = refused_at(disk.walk("/data/assets/g"));
        assert_eq!(at, Path::new("/data/assets"), "{kind:?}");
        assert!(!disk.made().contains(&PathBuf::from("/data/assets/g")));
    }
}

#[test]
fn what_cannot_be_looked_at_is_refused() {
    let steps = [PathBuf::from("/data")];
    let look = |_: &Path| Err(io::ErrorKind::PermissionDenied.into());
    let found = folders(&steps, &look, None);
    assert!(matches!(found, Err(StoreError::Io { .. })), "{found:?}");
}

/// The attribute of Windows, which only there is read from the disk.
#[test]
fn every_link_and_reparse_point_and_unknown_kind_is_barred() {
    assert_eq!(entry(false, 0x10, true, false), Entry::Folder);
    assert_eq!(entry(false, 0x20, false, true), Entry::File);
    assert_eq!(entry(true, 0, false, false), Entry::Barred);
    assert_eq!(entry(true, 0, true, false), Entry::Barred);
    assert_eq!(entry(false, 0x410, true, false), Entry::Barred);
    assert_eq!(entry(false, 0x400, false, true), Entry::Barred);
    assert_eq!(entry(false, 0, false, false), Entry::Barred);
}

#[test]
fn a_target_outside_the_root_has_no_levels() {
    for outside in ["/other/x", "/datax", "/data/../x", "/data/a/../../x"] {
        let found = levels(Path::new("/data"), Path::new(outside));
        assert!(
            matches!(found, Err(StoreError::LinkInTheWay(_))),
            "{outside}"
        );
    }
}
