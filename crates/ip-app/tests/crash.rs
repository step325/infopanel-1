//! The local report of an error nobody handles. Alone in its file: the hook is that of
//! the whole process.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;

use common::{Scratch, files};
use ip_app::logging::{Limits, Log};

#[test]
fn a_panic_leaves_a_report_and_a_line_in_the_log_and_old_reports_go() {
    let scratch = Scratch::new();
    let reports = scratch.path().join("reports");
    fs::create_dir_all(&reports).unwrap();
    for number in 0..12 {
        let old = format!("crash-19990101-0000{number:02}-1-0.log");
        fs::write(reports.join(old), b"old").unwrap();
    }
    let log = Log::to_folder(&reports, Limits::default());
    ip_app::crash::install(ip_store::DataDir::new(&reports), &reports, log);
    let thread = std::thread::Builder::new().name("victim".to_owned());
    let joined = thread.spawn(|| panic!("boom {}", 7)).unwrap().join();
    drop(std::panic::take_hook());
    assert!(joined.is_err());
    let found = files(&reports);
    let text = |prefix: &str| {
        let of_kind = found.iter().filter(|(path, _)| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with(prefix)
        });
        let all: Vec<String> = of_kind
            .map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned())
            .collect();
        all
    };
    let crashes = text("crash-");
    assert_eq!(crashes.len(), 10, "the newest ten are kept");
    let report = crashes.iter().find(|text| *text != "old").unwrap();
    assert!(report.contains("boom 7"), "{report}");
    assert!(report.contains("victim"), "{report}");
    assert!(report.contains(env!("CARGO_PKG_VERSION")), "{report}");
    let log = text("infopanel-").concat();
    assert!(log.contains("[FTL]") && log.contains("boom 7"), "{log}");
}
