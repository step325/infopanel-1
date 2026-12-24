//! When the catalogue may write over a folder that is there, and when it asks first.

#![allow(clippy::unwrap_used, clippy::panic)]

mod catalog_common;
mod files_common;

use catalog_common::{ASSET, answer, catalog, entry, release};
use files_common::{TempDir, zip_of};
use ip_plugins::{Catalog, CatalogError, InstallError, Installed, Release};

/// A catalogue whose plugin `owner/InfoPanel.A` downloads these entries.
struct Rig {
    catalog: Catalog,
    release: Release,
    root: TempDir,
}

impl Rig {
    fn new(entries: &[(&str, &str)]) -> Self {
        let zip = zip_of(entries).into_inner();
        let release = release(zip.len(), ASSET);
        let (catalog, _) = catalog(&[(ASSET, answer(200, zip))]);
        Self {
            catalog,
            release,
            root: TempDir::new(),
        }
    }

    fn install(&self) -> Result<Installed, CatalogError> {
        let external = self.root.path().join("plugins");
        self.catalog.install(&entry(), &self.release, &external)
    }

    fn over(&self, agreed: &str) -> Result<Installed, CatalogError> {
        let external = self.root.path().join("plugins");
        let release = &self.release;
        self.catalog
            .install_over(&entry(), release, &external, agreed)
    }
}

/// The folder and the mark that the question to the user is about.
fn asked(result: Result<Installed, CatalogError>) -> (String, Option<String>) {
    match result {
        Err(CatalogError::OtherPlugin { folder, hub }) => (folder, hub),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_plugin_installed_by_hand_under_another_name_is_replaced_once_the_user_agrees() {
    // As 1ZeeN/InfoPanel.EasyBluetooth, whose archive holds InfoPanel.EasyBT/.
    let rig = Rig::new(&[("InfoPanel.B/InfoPanel.B.dll", "new")]);
    rig.root
        .write("plugins/InfoPanel.B/InfoPanel.B.dll", "by hand");
    let dll = || rig.root.read("plugins/InfoPanel.B/InfoPanel.B.dll");
    assert_eq!(asked(rig.install()), ("InfoPanel.B".to_owned(), None));
    // Agreeing to replace one folder is not agreeing for another.
    assert!(rig.over("InfoPanel.C").is_err());
    assert_eq!(dll(), "by hand");
    rig.over("infopanel.b").unwrap();
    assert_eq!(dll(), "new");
    let hub = rig.root.read("plugins/InfoPanel.B/.hub");
    assert_eq!(hub, "owner/InfoPanel.A");
    // Marked by the original with its own name, it is updated without asking.
    rig.root
        .write("plugins/InfoPanel.B/.hub", "owner-infopanel.a");
    rig.install().unwrap();
}

#[test]
fn a_folder_marked_as_another_plugin_is_replaced_only_once_the_user_agrees() {
    // Whether or not it is named after the repository; agreeing is enough, or a plugin
    // that changed owner on GitHub could never be updated.
    for folder in ["InfoPanel.A", "InfoPanel.B"] {
        let main = format!("{folder}/{folder}.dll");
        let rig = Rig::new(&[(&main, "new")]);
        rig.root.write(&format!("plugins/{main}"), "theirs");
        let mark = format!("plugins/{folder}/.hub");
        rig.root.write(&mark, "another/InfoPanel.A\r\n");
        let expected = (folder.to_owned(), Some("another/InfoPanel.A".to_owned()));
        assert_eq!(asked(rig.install()), expected);
        assert_eq!(rig.root.read(&format!("plugins/{main}")), "theirs");
        rig.over(folder).unwrap();
        assert_eq!(rig.root.read(&format!("plugins/{main}")), "new");
        assert_eq!(rig.root.read(&mark), "owner/InfoPanel.A");
    }
}

#[test]
fn the_mark_of_what_an_interrupted_update_left_still_counts() {
    let rig = Rig::new(&[("InfoPanel.A.dll", "new")]);
    rig.root
        .write("plugins/.old.InfoPanel.A/.hub", "another/InfoPanel.A");
    let (folder, _) = asked(rig.install());
    assert_eq!(folder, "InfoPanel.A");
    assert_eq!(rig.root.names("plugins"), [".old.InfoPanel.A"]);
}

/// What a download would install is told before anything is written, and it installs
/// no other folder than those judged, though the user was not to be asked about it.
#[test]
fn a_downloaded_archive_installs_only_a_folder_that_was_judged() {
    let rig = Rig::new(&[("InfoPanel.B/InfoPanel.B.dll", "new")]);
    let external = rig.root.path().join("plugins");
    rig.root
        .write("plugins/InfoPanel.B/.hub", "owner/InfoPanel.A");
    let downloaded = || rig.catalog.download(&entry(), &rig.release).unwrap();
    assert_eq!(downloaded().folder_name(), "InfoPanel.B");
    let refused = downloaded().install(&entry(), &external, None, &["InfoPanel.A"]);
    let other = matches!(
        refused,
        Err(CatalogError::Install(InstallError::OtherFolder(_)))
    );
    assert!(other, "{refused:?}");
    assert_eq!(rig.root.names("plugins/InfoPanel.B"), [".hub"]);
    let judged = ["InfoPanel.A", "infopanel.b"];
    downloaded()
        .install(&entry(), &external, None, &judged)
        .unwrap();
    assert_eq!(rig.root.read("plugins/InfoPanel.B/InfoPanel.B.dll"), "new");
}
