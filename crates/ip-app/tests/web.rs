//! The web server inside the program: started and stopped as the settings ask, showing
//! the profiles as the drawing shares them. The nearest tests are those of `ip-web`,
//! which give the server pictures made by hand and know no settings.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod web_client;
mod windows_fake;

use std::fs;
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use common::{Scratch, add_profile, wiring};
use egui_kittest::kittest::Queryable;
use ip_app::app::{Wiring, run_window};
use ip_app::mailbox;
use ip_model::WebServerSettings;
use ip_store::{DataDir, Store, fresh_settings};
use ip_ui::Page;
use web_client::{get, listening, picture};
use windows_fake::{LIMIT, alone, fake_windows, frame, play, to_the_end, until, window};

/// The demo data with these settings of the web server.
fn program(scratch: &Scratch, web: WebServerSettings) -> Wiring {
    let wiring = wiring(scratch);
    let store = Store::new(DataDir::new(scratch.path().join("data")));
    let mut settings = fresh_settings();
    settings.web_server = web;
    store.save_settings(&settings).unwrap();
    wiring
}

fn on_this_computer(enabled: bool) -> WebServerSettings {
    WebServerSettings {
        enabled,
        listen_port: 0,
        refresh_rate: 200,
        ..WebServerSettings::default()
    }
}

/// UI-07, 11-02, 11-11, 11-16, 12-31: the server of the saved settings is there from the
/// start, shows every profile and its picture without the `FPS` band, and is gone with
/// the program.
#[test]
fn the_server_of_the_settings_shows_the_profiles_without_the_band_until_the_end() {
    let _turn = alone();
    let scratch = Scratch::new();
    let wiring = program(&scratch, on_this_computer(true));
    add_profile(
        &scratch.path().join("data"),
        "Second",
        "<ShowFps>true</ShowFps>",
    );
    let mut served = None;
    play(&wiring, |window, seen| {
        seen.opened();
        // The last window opened is that of "Second", which has nothing but the band.
        seen.opened();
        let address = listening(window);
        served = Some(address);
        let host = address.to_string();
        let (status, page) = get(window, address, "/", &host);
        let page = String::from_utf8(page).unwrap();
        assert_eq!(status, 200);
        assert!(page.contains("Demo") && page.contains("Second"), "{page}");
        let (status, viewer) = get(window, address, "/1", "localhost");
        assert!(status == 200 && String::from_utf8_lossy(&viewer).contains("200"));
        let (status, file) = get(window, address, "/0/image", &host);
        assert_eq!(status, 200);
        let (width, height, _) = picture(&file);
        assert_eq!((width, height), (640, 360));
        let (status, file) = get(window, address, "/1/image", &host);
        assert_eq!((status, picture(&file)), (200, (200, 100, true)));
        let shown = seen.picture();
        let data = shown.data();
        assert!(
            data.as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[..] != data[..4]),
            "no band"
        );
        // A name of the computer is not needed to reach it from itself.
        let name = ip_platform::host_names().into_iter().next().unwrap();
        assert_eq!(get(window, address, "/", &name).0, 403);
    });
    assert!(TcpStream::connect(served.unwrap()).is_err(), "stopped");
}

/// UI-110, CFG-09, CFG-14, 11-03, 11-11: the switch of the page.
#[test]
fn the_switch_of_the_page_starts_and_stops_the_server_while_the_program_runs() {
    let _turn = alone();
    let scratch = Scratch::new();
    let wiring = program(&scratch, on_this_computer(false));
    play(&wiring, |window, _| {
        assert_eq!(window.state().backend().web_address(), None);
        window.state_mut().state_mut().go_to(Page::Settings);
        window.run_steps(3);
        window.get_by_label("Enable webserver").click();
        let address = listening(window);
        assert_eq!(get(window, address, "/", &address.to_string()).0, 200);
        window.get_by_label("Enable webserver").click();
        until(window, "still on", |state| {
            !state.settings.web_server.enabled
        });
        let started = Instant::now();
        while window.state().backend().web_address().is_some() {
            assert!(started.elapsed() < LIMIT, "still listening");
            frame(window);
        }
        assert!(TcpStream::connect(address).is_err());
    });
}

/// A profile with no window, no panel and no page is drawn when the web asks for it.
#[test]
fn a_profile_nobody_else_shows_is_drawn_for_the_web() {
    let _turn = alone();
    let scratch = Scratch::new();
    let wiring = program(&scratch, on_this_computer(true));
    let list = scratch.path().join("data/profiles.xml");
    let inactive = fs::read_to_string(&list)
        .unwrap()
        .replace("<Active>true</Active>", "<Active>false</Active>");
    fs::write(list, inactive).unwrap();
    let interface = |state, program| {
        let mut window = window(state, program);
        let address = listening(&mut window);
        let (status, file) = get(&mut window, address, "/0/image", &address.to_string());
        assert_eq!(status, 200);
        let (width, height, alike) = picture(&file);
        assert_eq!((width, height, alike), (640, 360, false));
        window.state_mut().state_mut().exit();
        to_the_end(&mut window);
        Ok(())
    };
    let windows = fake_windows(|seen| seen.nothing_else_opens(Duration::from_millis(200)));
    run_window(&wiring, mailbox(), windows, interface).unwrap();
}

/// The original only writes it in its log; here the user is told, and the program and
/// the switch stay as they are.
#[test]
fn a_port_taken_by_another_program_is_told() {
    let _turn = alone();
    let scratch = Scratch::new();
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = i32::from(taken.local_addr().unwrap().port());
    let web = WebServerSettings {
        listen_port: port,
        ..on_this_computer(true)
    };
    let wiring = program(&scratch, web);
    play(&wiring, |window, _| {
        let started = Instant::now();
        while window
            .query_all_by_label_contains("already in use")
            .next()
            .is_none()
        {
            assert!(started.elapsed() < LIMIT, "not told");
            frame(window);
        }
        assert_eq!(window.state().backend().web_address(), None);
        assert!(window.state().state().settings.web_server.enabled);
    });
}
