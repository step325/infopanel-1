use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{Dialogs, Returning, local};

/// Windows the user closes without choosing.
struct Cancelled;

impl Dialogs for Cancelled {
    fn file(&mut self, _: &[&str]) -> Option<PathBuf> {
        None
    }

    fn files(&mut self, _: &[&str]) -> Vec<PathBuf> {
        Vec::new()
    }

    fn folder(&mut self) -> Option<PathBuf> {
        None
    }
}

#[test]
fn every_window_of_choice_is_followed_by_the_return_also_when_cancelled() {
    let count = Rc::new(Cell::new(0));
    let counted = count.clone();
    let mut windows = Returning {
        shown: Cancelled,
        back: Box::new(move || counted.set(counted.get() + 1)),
    };
    assert_eq!(windows.file(&["png"]), None);
    assert_eq!(count.get(), 1);
    assert!(windows.files(&["png"]).is_empty());
    assert_eq!(count.get(), 2);
    assert_eq!(windows.folder(), None);
    assert_eq!(count.get(), 3);
}

#[test]
fn what_is_on_a_server_or_a_device_is_not_taken() {
    assert!(local(Path::new("/home/someone/picture.png")));
    assert!(!local(Path::new(r"\\server\share\picture.png")));
    assert!(!local(Path::new("//server/share/picture.png")));
    assert!(!local(Path::new(r"\\.\PhysicalDrive0")));
}
