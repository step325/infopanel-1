//! A fake network and one plugin of the registry, for the tests of the catalogue.

#![allow(dead_code)] // each test binary uses its own part
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use ip_plugins::{
    Catalog, Fetch, FetchError, Registry, RegistryEntry, Release, Response, parse_releases,
};

pub const API: &str = "https://api.github.com/repos/owner/InfoPanel.A/releases?per_page=20";
pub const ASSET: &str =
    "https://github.com/owner/InfoPanel.A/releases/download/v2.0.0/InfoPanel.A.zip";

#[derive(Default)]
pub struct FakeFetch {
    answers: BTreeMap<String, Response>,
    pub asked: Mutex<Vec<String>>,
}

impl Fetch for FakeFetch {
    fn get(&self, url: &str, _limit: u64) -> Result<Response, FetchError> {
        self.asked.lock().unwrap().push(url.to_owned());
        let found = self.answers.get(url).cloned();
        found.ok_or_else(|| FetchError(format!("no network: {url}")))
    }
}

pub fn answer(status: u16, body: impl Into<Vec<u8>>) -> Response {
    Response {
        status,
        body: body.into(),
        rate_remaining: None,
        rate_reset: None,
    }
}

pub fn entry() -> RegistryEntry {
    let json = br#"{"plugins":[{"repo":"owner/InfoPanel.A","name":"A"}]}"#;
    Registry::parse(json).unwrap().entries()[0].clone()
}

pub fn release(size: usize, url: &str) -> Release {
    let json = format!(
        r#"[{{"tag_name":"v2.0.0","assets":[{{"name":"InfoPanel.A.zip","size":{size},
        "browser_download_url":"{url}"}}]}}]"#
    );
    parse_releases(json.as_bytes()).unwrap().remove(0)
}

pub fn catalog(answers: &[(&str, Response)]) -> (Catalog, Arc<FakeFetch>) {
    let fetch = Arc::new(FakeFetch {
        answers: answers
            .iter()
            .map(|(u, r)| ((*u).to_owned(), r.clone()))
            .collect(),
        asked: Mutex::default(),
    });
    (Catalog::new(fetch.clone()), fetch)
}
