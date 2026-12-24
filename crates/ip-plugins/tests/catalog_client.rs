//! The catalogue against a fake network: nothing here leaves the machine.

#![allow(clippy::unwrap_used, clippy::panic)]

mod catalog_common;
mod files_common;

use std::time::{Duration, Instant};

use catalog_common::{API, ASSET, answer, catalog, entry, release};
use files_common::{TempDir, data, zip_of};
use ip_plugins::{
    CatalogError, Fetch, HttpFetch, PluginFolders, Response, Status, discover_plugins,
    latest_release, status_of,
};

#[test]
fn the_registry_comes_from_the_public_file_of_the_repository() {
    let url = "https://raw.githubusercontent.com/emaspa/infopanel-1/HEAD/plugins.json";
    let file = include_bytes!("../../../plugins.json").to_vec();
    let (catalog, _) = catalog(&[(url, answer(200, file))]);
    assert_eq!(catalog.registry().unwrap().entries().len(), 19);
}

#[test]
fn releases_are_asked_once_an_hour() {
    // GitHub allows 60 questions an hour to an address that does not sign in.
    let body = data("github-releases.json");
    let (catalog, fetch) = catalog(&[(API, answer(200, body))]);
    let start = Instant::now();
    for minutes in [0, 30, 59, 61] {
        let now = start + Duration::from_secs(minutes * 60);
        assert_eq!(catalog.releases(&entry(), now).unwrap().len(), 3);
    }
    assert_eq!(fetch.asked.lock().unwrap().len(), 2);
}

#[test]
fn the_limit_of_github_and_other_answers_are_told_apart() {
    let limited = Response {
        rate_remaining: Some(0),
        rate_reset: Some(1_798_086_181),
        ..answer(403, "{}")
    };
    let cases = [
        (limited, "limit"),
        (answer(404, "{}"), "missing"),
        (answer(500, ""), "other"),
    ];
    for (response, expected) in cases {
        let (catalog, _) = catalog(&[(API, response)]);
        let error = catalog.releases(&entry(), Instant::now()).unwrap_err();
        let got = match error {
            CatalogError::RateLimited { reset: Some(_) } => "limit",
            CatalogError::NotFound => "missing",
            CatalogError::Status(500) => "other",
            _ => "unexpected",
        };
        assert_eq!(got, expected);
    }
}

#[test]
fn a_release_is_downloaded_installed_and_marked_as_from_the_catalogue() {
    let zip = zip_of(&[("InfoPanel.A.dll", "a")]).into_inner();
    let release = release(zip.len(), ASSET);
    // The name of the download does not say the folder: the repository does.
    let (catalog, _) = catalog(&[(ASSET, answer(200, zip))]);
    let root = TempDir::new();
    let external = root.path().join("plugins");
    let done = catalog.install(&entry(), &release, &external).unwrap();
    assert_eq!(done.folder_name, "InfoPanel.A");
    assert_eq!(root.read("plugins/InfoPanel.A/.hub"), "owner/InfoPanel.A");
}

#[test]
fn a_download_that_is_cut_elsewhere_or_hides_another_plugin_is_refused() {
    let zip = zip_of(&[("InfoPanel.B/InfoPanel.B.dll", "hostile")]).into_inner();
    let elsewhere = "https://example.org/InfoPanel.A.zip";
    let (catalog, fetch) = catalog(&[(ASSET, answer(200, zip.clone()))]);
    let root = TempDir::new();
    root.write("plugins/InfoPanel.B/InfoPanel.B.dll", "mine");
    let external = root.path().join("plugins");
    let cut = catalog.install(&entry(), &release(zip.len() + 1, ASSET), &external);
    assert!(matches!(cut, Err(CatalogError::Incomplete)), "{cut:?}");
    let other = catalog.install(&entry(), &release(zip.len(), ASSET), &external);
    assert!(
        matches!(other, Err(CatalogError::OtherPlugin(_))),
        "{other:?}"
    );
    assert_eq!(root.read("plugins/InfoPanel.B/InfoPanel.B.dll"), "mine");
    let asked = fetch.asked.lock().unwrap().len();
    let outside = catalog.install(&entry(), &release(1, elsewhere), &external);
    assert!(
        matches!(outside, Err(CatalogError::UntrustedUrl)),
        "{outside:?}"
    );
    assert_eq!(fetch.asked.lock().unwrap().len(), asked);
}

#[test]
fn a_plugin_installed_by_hand_under_another_name_is_replaced_once_the_user_agrees() {
    // As 1ZeeN/InfoPanel.EasyBluetooth, whose archive holds InfoPanel.EasyBT/.
    let zip = zip_of(&[("InfoPanel.B/InfoPanel.B.dll", "new")]).into_inner();
    let release = release(zip.len(), ASSET);
    let (catalog, _) = catalog(&[(ASSET, answer(200, zip))]);
    let root = TempDir::new();
    root.write("plugins/InfoPanel.B/InfoPanel.B.dll", "by hand");
    let external = root.path().join("plugins");
    let dll = || root.read("plugins/InfoPanel.B/InfoPanel.B.dll");
    let over = |agreed| catalog.install_over(&entry(), &release, &external, agreed);
    let asked = catalog.install(&entry(), &release, &external);
    assert!(
        matches!(&asked, Err(CatalogError::OtherPlugin(name)) if name == "InfoPanel.B"),
        "{asked:?}"
    );
    // Agreeing to replace one folder is not agreeing for another.
    assert!(over("InfoPanel.C").is_err());
    // A plugin the catalogue knows as another one is not replaced by agreeing.
    root.write("plugins/InfoPanel.B/.hub", "other/InfoPanel.B");
    assert!(over("InfoPanel.B").is_err());
    assert_eq!(dll(), "by hand");
    std::fs::remove_file(external.join("InfoPanel.B/.hub")).unwrap();
    over("infopanel.b").unwrap();
    assert_eq!(dll(), "new");
    assert_eq!(root.read("plugins/InfoPanel.B/.hub"), "owner/InfoPanel.A");
    // Marked by the original with its own name, it is updated without asking.
    root.write("plugins/InfoPanel.B/.hub", "owner-infopanel.a");
    catalog.install(&entry(), &release, &external).unwrap();
}

#[test]
fn installed_and_updatable_follow_the_folder_and_the_hub_file() {
    let root = TempDir::new();
    let folders = PluginFolders {
        bundled: root.path().join("none"),
        external: root.path().join("plugins"),
    };
    let releases = [release(1, ASSET)];
    let latest = latest_release(&releases);
    let status = || status_of(&entry(), &discover_plugins(&folders).packages, latest);
    assert_eq!(status(), Status::NotInstalled);
    root.write(
        "plugins/infopanel.a/PluginInfo.ini",
        "[PluginInfo]\nVersion=1.0\n",
    );
    let expected = Status::UpdateAvailable {
        installed: "1.0".to_owned(),
        latest: "2.0.0".to_owned(),
    };
    assert_eq!(status(), expected);
    root.write(
        "plugins/infopanel.a/PluginInfo.ini",
        "[PluginInfo]\nVersion=2.0.0\n",
    );
    assert_eq!(status(), Status::Installed);
    std::fs::rename(
        folders.external.join("infopanel.a"),
        folders.external.join("Renamed"),
    )
    .unwrap();
    assert_eq!(status(), Status::NotInstalled);
    root.write("plugins/Renamed/.hub", "owner/InfoPanel.A");
    assert_eq!(status(), Status::Installed);
    // The original writes the name of the plugin in its catalogue, seen on 24/12/2026.
    root.write("plugins/Renamed/.hub", "owner-infopanel.a\r\n");
    assert_eq!(status(), Status::Installed);
    root.write("plugins/Renamed/.hub", "other-infopanel.a");
    assert_eq!(status(), Status::NotInstalled);
}

#[test]
fn the_real_network_refuses_anything_but_https() {
    // Refused before a connection is opened.
    let error = HttpFetch::new()
        .get("http://127.0.0.1:9/x", 10)
        .unwrap_err();
    assert!(error.0.to_lowercase().contains("https"), "{error}");
}
