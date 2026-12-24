//! The notification of a new version from the icon.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod fake_shell;
mod windows_fake;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::Scratch;
use egui_kittest::kittest::Queryable;
use fake_shell::{FakeShell, program};
use ip_app::{PluginSystem, SystemPlugins};
use ip_platform::SystemEvent;
use ip_plugins::{Fetch, FetchError, HostLauncher, ImageOpener, Response};
use ip_ui::Page;
use windows_fake::{LIMIT, frame, play, until, wait};

/// GitHub as a test says: one release of the program, newer than the one running.
#[derive(Debug, Clone, Copy)]
struct Releases;

impl Fetch for Releases {
    fn get(&self, url: &str, _limit: u64) -> Result<Response, FetchError> {
        assert!(url.contains("/repos/step325/infopanel-1/releases"), "{url}");
        Ok(Response {
            status: 200,
            body: br#"[{"tag_name":"v9.0.0","body":"- new","assets":[]}]"#.to_vec(),
            rate_remaining: None,
            rate_reset: None,
        })
    }
}

impl PluginSystem for Releases {
    fn launcher(&self, program: &Path, data: &Path) -> Result<Arc<dyn HostLauncher>, String> {
        SystemPlugins.launcher(program, data)
    }

    fn opener(&self) -> Box<dyn ImageOpener> {
        SystemPlugins.opener()
    }

    fn fetch(&self) -> Arc<dyn Fetch> {
        Arc::new(*self)
    }
}

/// UI-100, 12-36: a newer version is notified once from the icon, also an icon that
/// comes after the check, and a click on it opens the page of the updates.
#[test]
fn a_new_version_is_notified_once_from_the_icon_and_opens_its_page() {
    let scratch = Scratch::new();
    let shell = FakeShell::default();
    let mut wiring = program(&scratch, &shell, |_| {});
    wiring.plugins = Arc::new(Releases);
    let ready = (
        "InfoPanel Update Available".to_owned(),
        "Version 9.0.0 is ready to download.".to_owned(),
    );
    play(&wiring, |window, _| {
        window.state_mut().state_mut().go_to(Page::Updates);
        window.run_steps(3);
        window.get_by_label("Check for updates").click();
        until(window, "not checked", |state| {
            state.available_update().is_some()
        });
        wait(window, Duration::from_millis(300));
        assert!(shell.notified.lock().unwrap().is_empty(), "no icon yet");
        shell.icon(window, true);
        let started = Instant::now();
        while shell.notified.lock().unwrap().is_empty() {
            assert!(started.elapsed() < LIMIT, "not notified");
            frame(window);
        }
        window.get_by_label("Check for updates").click();
        wait(window, Duration::from_millis(500));
        assert_eq!(*shell.notified.lock().unwrap(), [ready]);
        window.state_mut().state_mut().go_to(Page::Home);
        shell.tell(window, SystemEvent::NotificationClicked);
        until(window, "not on the page", |state| {
            state.page() == Page::Updates
        });
    });
}
