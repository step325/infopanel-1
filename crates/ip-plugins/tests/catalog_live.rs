//! The only test that goes out on the network, run by hand:
//! `cargo test -p ip-plugins --test catalog_live -- --ignored`.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Instant;

use ip_plugins::{Catalog, HttpFetch, latest_release};

#[test]
#[ignore = "reads the public registry and one release list from GitHub"]
fn the_real_registry_and_the_releases_of_its_first_plugin_are_read() {
    let catalog = Catalog::new(Arc::new(HttpFetch::new()));
    let registry = catalog.registry().unwrap();
    assert!(!registry.entries().is_empty());
    let entry = &registry.entries()[0];
    let releases = catalog.releases(entry, Instant::now()).unwrap();
    assert!(latest_release(&releases).is_some(), "{}", entry.repo);
}
