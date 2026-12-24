//! Runs [`LibreService`] against the fake helper script.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs, process};

use ip_sensors::libre::{HelperCommand, LibreService, LibreSettings, RestartPolicy, Timings};
use ip_sensors::{BlockKey, SensorStore};

pub const PATIENCE: Duration = Duration::from_secs(10);

pub fn timings() -> Timings {
    Timings {
        hello: Duration::from_secs(5),
        silence: Duration::from_secs(20),
        grace: Duration::from_millis(500),
        restart: RestartPolicy {
            first_delay: Duration::from_millis(20),
            max_restarts: 2,
            healthy_after: Duration::from_secs(600),
        },
    }
}

/// Removes the log once the service, declared before it, has stopped the helper.
pub struct LogFile(pub PathBuf);

impl Drop for LogFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub struct Fake {
    pub service: LibreService,
    pub store: Arc<SensorStore>,
    pub file: LogFile,
}

impl Fake {
    pub fn start(mode: &str, timings: Timings) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let log = env::temp_dir().join(format!("ip-libre-{}-{n}.log", process::id()));
        let _ = fs::remove_file(&log);
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let command = HelperCommand::new("/bin/sh")
            .arg(data.join("fake_helper.sh"))
            .arg(mode)
            .arg(&log)
            .arg(data.join("libre_protocol.jsonl"));
        let store = Arc::new(SensorStore::new());
        let settings = LibreSettings::default();
        let service =
            LibreService::start_with(command, settings, Arc::clone(&store), timings).unwrap();
        Self {
            service,
            store,
            file: LogFile(log),
        }
    }

    pub fn log(&self) -> Vec<String> {
        lines(&self.file)
    }

    pub fn sensors(&self) -> usize {
        self.store.snapshot().block(&BlockKey::Libre).count()
    }
}

pub fn lines(file: &LogFile) -> Vec<String> {
    let text = fs::read_to_string(&file.0).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

pub fn wait_for(what: impl Fn() -> bool) {
    let start = Instant::now();
    while !what() {
        assert!(start.elapsed() < PATIENCE, "timed out");
        thread::sleep(Duration::from_millis(5));
    }
}
