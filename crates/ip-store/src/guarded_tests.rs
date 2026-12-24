//! Whether where a path leads can be told, on a disk the test makes up: a root that is
//! not there, as a drive letter with nothing behind it, cannot be had on Linux.

use std::io;
use std::path::{Path, PathBuf};

use super::followable_on;

/// A disk that has `present` and nothing else.
fn disk(present: &[&str]) -> impl Fn(&Path) -> io::Result<bool> {
    let present: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
    move |part| Ok(present.iter().any(|there| there == part))
}

#[test]
fn a_part_not_made_yet_is_none_but_a_root_that_is_not_there_is() {
    let path = Path::new("/disk/user/data");
    for present in [&["/", "/disk"][..], &["/"][..]] {
        followable_on(path, &disk(present)).unwrap();
    }
    // Nothing at all answers, not even the root: a disk taken away.
    let gone = followable_on(path, &disk(&[])).unwrap_err();
    assert_eq!(gone.kind(), io::ErrorKind::NotFound);
}

#[test]
fn a_part_that_is_there_and_cannot_be_told_is_an_error() {
    let nowhere = |part: &Path| match part == Path::new("/link") {
        true => Err(io::ErrorKind::PermissionDenied.into()),
        false => Ok(true),
    };
    let refused = followable_on(Path::new("/link/data"), &nowhere).unwrap_err();
    assert_eq!(refused.kind(), io::ErrorKind::PermissionDenied);
}
