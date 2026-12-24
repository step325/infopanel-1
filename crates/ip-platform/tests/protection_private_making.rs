//! The making of the folder of the hosts of one user: in what order, what is restricted
//! and what is refused. The walk is in `protection_private.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;
mod private;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use acl::*;
use disk::{DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::{Disk, Element, Making, PlatformError, ensure_private_judged};
use private::*;

/// A disk that the making changes.
struct Changing(RefCell<Fake>);

impl Disk for Changing {
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        self.0.borrow().resolve(path)
    }

    fn on_fixed_drive(&self, path: &Path) -> bool {
        self.0.borrow().on_fixed_drive(path)
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        self.0.borrow().list(folder)
    }

    fn read(&self, path: &Path) -> Option<Element> {
        self.0.borrow().read(path)
    }
}

/// Runs the making; restricting a folder gives it the private permissions.
fn ensure(fake: Fake) -> (Result<(), PlatformError>, Vec<(String, Making)>) {
    let disk = Changing(RefCell::new(fake));
    let asked = RefCell::new(Vec::new());
    let done = ensure_private_judged(Path::new(MINE), &disk, |path, making| {
        let path_text = path.to_string_lossy().into_owned();
        asked.borrow_mut().push((path_text.clone(), making));
        if making == Making::Restrict {
            disk.0.borrow_mut().set(&path_text, DIRECTORY, private());
        }
        Ok(())
    });
    (done, asked.into_inner())
}

#[test]
fn the_shared_folder_is_made_first_and_then_the_private_ones() {
    let (done, asked) = ensure(made());
    done.unwrap();
    let wanted = [
        (SHARED, Making::Shared),
        (HOSTS, Making::Private),
        (MINE, Making::Private),
    ];
    assert_eq!(asked, wanted.map(|(path, how)| (path.to_owned(), how)));
}

#[test]
fn a_wider_folder_of_administrators_is_restricted_and_one_of_others_refused() {
    let wide = granting(private(), USERS, 0x12_00a9, false);
    for owner in [ADMINISTRATORS, "S-1-5-18"] {
        let mut fake = made();
        let mut wide = wide.clone();
        wide.owner = owner.to_owned();
        fake.set(HOSTS, DIRECTORY, wide);
        let (done, asked) = ensure(fake);
        done.unwrap();
        assert!(
            asked.contains(&(HOSTS.to_owned(), Making::Restrict)),
            "{owner}"
        );
    }
    let mut owned = wide;
    owned.owner = USER.to_owned();
    for (attributes, security) in [(DIRECTORY, owned), (DIRECTORY | REPARSE_POINT, private())] {
        let mut fake = made();
        fake.set(HOSTS, attributes, security);
        let (done, asked) = ensure(fake);
        assert!(done.is_err(), "{done:?}");
        // Nothing is changed, and nothing made inside.
        assert_eq!(asked.last().unwrap(), &(HOSTS.to_owned(), Making::Private));
    }
}

/// Nothing is made inside a shared folder of others, and what the folder of the user
/// holds is judged when the three folders are good.
#[test]
fn the_making_judges_the_shared_folder_first_and_the_content_last() {
    let mut fake = made();
    let open = granting(usual(Path::new(SHARED)), EVERYONE, MODIFY, false);
    fake.set(SHARED, DIRECTORY, open);
    let (done, asked) = ensure(fake);
    assert!(done.is_err(), "{done:?}");
    assert_eq!(asked, [(SHARED.to_owned(), Making::Shared)]);
    let mut fake = made();
    let read = granting(private(), USERS, 0x12_00a9, false);
    fake.set(LOG, 0x20, read);
    let (done, _) = ensure(fake);
    assert!(not_private(&done, LOG), "{done:?}");
}
