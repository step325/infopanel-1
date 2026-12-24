//! The system the plugins of a test meet.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_app::{Guard, PluginSystem};
use ip_plugins::fake::FakeLauncher;
use ip_plugins::{
    Fetch, FetchError, HostLauncher, ImageMemory, ImageOpener, REGISTRY_URL, Response,
    RestartPolicy, Timings,
};

use super::host::{self, Said};
use super::judge::Judge;

pub const CLOCK_REPO: &str = "owner/InfoPanel.Clock";
const ASSET: &str = "https://github.com/owner/InfoPanel.Clock/releases/download/v2/x.zip";

/// The registry, the releases of the clock and its archive.
#[derive(Default)]
struct Net(Mutex<BTreeMap<String, Vec<u8>>>);

impl Fetch for Net {
    fn get(&self, url: &str, _limit: u64) -> Result<Response, FetchError> {
        let found = self.0.lock().unwrap().get(url).cloned();
        let body = found.ok_or_else(|| FetchError(format!("no network: {url}")))?;
        Ok(Response {
            status: 200,
            body,
            rate_remaining: None,
            rate_reset: None,
        })
    }
}

/// A red picture of 4 by 2, both buffers alike.
struct Red(Vec<u8>);

impl ImageMemory for Red {
    fn size(&self) -> usize {
        self.0.len()
    }

    fn active_index(&self) -> u32 {
        0
    }

    fn read(&self, offset: usize, into: &mut [u8]) -> bool {
        let end = offset + into.len();
        let Some(found) = self.0.get(offset..end) else {
            return false;
        };
        into.copy_from_slice(found);
        true
    }
}

struct Memories;

impl ImageOpener for Memories {
    fn open(&self, _: &str, _: usize) -> io::Result<Arc<dyn ImageMemory>> {
        let mut bytes: Vec<u8> = [0_u32, 4, 2, 0]
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        bytes.extend([255_u8, 0, 0, 255].repeat(16));
        Ok(Arc::new(Red(bytes)))
    }
}

/// Hosts in memory, driven by [`host::drive`].
#[derive(Clone)]
pub struct FakeSystem {
    launcher: Arc<FakeLauncher>,
    net: Arc<Net>,
    pub said: Said,
    told: Arc<Mutex<Option<PathBuf>>>,
    private: Arc<Mutex<Vec<PathBuf>>>,
    /// How long a host is given to answer that it is leaving.
    pub shutdown: Duration,
}

impl std::fmt::Debug for FakeSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FakeSystem")
    }
}

impl FakeSystem {
    pub fn new() -> Self {
        let (launcher, hosts) = FakeLauncher::new();
        let said = Said::default();
        host::drive(hosts, said.clone());
        Self {
            launcher: Arc::new(launcher),
            net: Arc::default(),
            said,
            told: Arc::default(),
            private: Arc::default(),
            shutdown: Duration::from_secs(2),
        }
    }

    /// The folder the hosts were told to write in.
    pub fn host_data(&self) -> Option<PathBuf> {
        self.told.lock().unwrap().clone()
    }

    /// The folders asked to be private.
    pub fn made_private(&self) -> Vec<PathBuf> {
        let mut asked = self.private.lock().unwrap().clone();
        asked.dedup();
        asked
    }

    /// A catalogue with the clock, whose one release is `archive`.
    pub fn publish(&self, archive: Vec<u8>) {
        let registry = format!(r#"{{"plugins":[{{"repo":"{CLOCK_REPO}","name":"Clock"}}]}}"#);
        let size = archive.len();
        let releases = format!(
            r#"[{{"tag_name":"v2.0.0","body":"- a new face","assets":[{{"name":"InfoPanel.Clock.zip",
            "size":{size},"browser_download_url":"{ASSET}"}}]}}]"#
        );
        let api = format!("https://api.github.com/repos/{CLOCK_REPO}/releases?per_page=20");
        let mut net = self.net.0.lock().unwrap();
        net.insert(REGISTRY_URL.to_owned(), registry.into_bytes());
        net.insert(api, releases.into_bytes());
        net.insert(ASSET.to_owned(), archive);
    }
}

impl PluginSystem for FakeSystem {
    fn launcher(&self, _: &Path, data: &Path) -> Result<Arc<dyn HostLauncher>, String> {
        *self.told.lock().unwrap() = Some(data.to_path_buf());
        Ok(self.launcher.clone())
    }

    fn opener(&self) -> Box<dyn ImageOpener> {
        Box::new(Memories)
    }

    fn fetch(&self) -> Arc<dyn Fetch> {
        self.net.clone()
    }

    fn guard(&self) -> Arc<dyn Guard> {
        Arc::new(Judge(self.private.clone()))
    }

    fn timings(&self) -> Timings {
        let second = Duration::from_secs(1);
        Timings {
            connect: second * 5,
            initialize: second * 10,
            loaded: second * 2,
            call: second * 5,
            shutdown: self.shutdown,
            exit: second,
            poll: Duration::from_millis(10),
            restart: RestartPolicy::default(),
        }
    }
}
