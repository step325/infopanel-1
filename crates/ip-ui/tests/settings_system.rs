//! The settings that reach outside the program: web server, data folder, PawnIO.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::net::Ipv4Addr;

use common::{
    Fake, TempDir, Ui, choose, click, click_last, on_page, says, settings, settings_page,
};
use common::{shows, state, write};
use eframe::egui;
use egui_kittest::kittest::{NodeT, Queryable};
use ip_sensors::pawnio;
use ip_ui::Page;

const EXTERNAL: &str = "Read an external LibreHardwareMonitor";
const ADDRESS: &str = "Address of the external program";

#[test]
fn the_web_server_lists_offer_the_values_of_the_original() {
    let dir = TempDir::new();
    let backend = Fake {
        addresses: vec![Ipv4Addr::new(192, 168, 1, 7), Ipv4Addr::new(169, 254, 3, 3)],
        ..Fake::default()
    };
    let mut ui = settings_page(&dir, backend);
    ui.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Listen IP")
        .click();
    ui.run();
    assert!(shows(&ui, "192.168.1.7"));
    assert!(!says(&ui, "169.254"));
    click(&mut ui, "192.168.1.7");
    assert_eq!(settings(&ui).web_server.listen_ip, "192.168.1.7");
    choose(&mut ui, "Listen Port", "10001");
    assert_eq!(settings(&ui).web_server.listen_port, 10001);
    choose(&mut ui, "Refresh Rate", "1000");
    assert_eq!(settings(&ui).web_server.refresh_rate, 1000);
}

#[test]
fn address_port_and_rate_are_locked_while_the_server_runs() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    let disabled = |ui: &Ui, label: &str| {
        let role = egui::accesskit::Role::ComboBox;
        ui.get_by_role_and_label(role, label)
            .accesskit_node()
            .is_disabled()
    };
    assert!(!disabled(&ui, "Listen Port"));
    click(&mut ui, "Enable webserver");
    for list in ["Listen IP", "Listen Port", "Refresh Rate"] {
        assert!(disabled(&ui, list), "{list}");
    }
}

#[test]
fn the_data_folder_is_opened() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    click(&mut ui, "Open Folder");
    let root = ui.state().state().store.dir().root().to_path_buf();
    assert_eq!(ui.state().backend().opened_folders, [root]);
}

#[test]
fn a_missing_pawnio_leads_to_its_download_page() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    assert!(shows(&ui, "Click to check"));
    click(&mut ui, "Check Status");
    assert!(shows(&ui, "Not installed"));
    assert!(says(&ui, "PawniO is not installed."));
    click(&mut ui, "Open download page");
    assert_eq!(ui.state().backend().opened_links, [pawnio::DOWNLOAD_PAGE]);
    assert!(!says(&ui, "PawniO is not installed."));
}

/// UI-09: the question the program raises at its start, once.
#[test]
fn a_driver_the_program_found_missing_is_asked_about_once() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["Desk"]);
    state.driver_missing = Some(pawnio::Status::NotInstalled);
    let mut ui = on_page(state, Page::Profiles, Fake::default());
    assert!(says(&ui, "PawniO is not installed."));
    click(&mut ui, "Cancel");
    ui.run();
    assert!(!says(&ui, "PawniO is not installed."));
    assert!(ui.state().backend().opened_links.is_empty());
}

#[test]
fn an_installed_pawnio_is_only_reported() {
    let dir = TempDir::new();
    let status = pawnio::Status::from_display_version(Some("2.1.0.0"));
    let backend = Fake {
        pawnio: status,
        ..Fake::default()
    };
    let mut ui = settings_page(&dir, backend);
    click(&mut ui, "Check Status");
    assert!(says(&ui, "is installed and up to date."));
    assert!(!shows(&ui, "Open download page"));
}

#[test]
fn an_outdated_pawnio_can_be_left_as_it_is() {
    let dir = TempDir::new();
    let backend = Fake {
        pawnio: pawnio::Status::from_display_version(Some("1.0")),
        ..Fake::default()
    };
    let mut ui = settings_page(&dir, backend);
    click(&mut ui, "Check Status");
    assert!(says(&ui, "PawniO is outdated"));
    click_last(&mut ui, "Cancel");
    assert!(!says(&ui, "PawniO is outdated"));
    assert!(ui.state().backend().opened_links.is_empty());
}

/// LibreHardwareMonitor mode B, which the original does not have.
#[test]
fn an_external_monitor_is_chosen_with_its_address() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    let external = |ui: &Ui| settings(ui).sensors.libre_hardware_monitor_external.clone();
    assert!(!shows(&ui, ADDRESS));
    click(&mut ui, EXTERNAL);
    assert_eq!(external(&ui).as_deref(), Some("127.0.0.1:8085"));
    assert!(!shows(&ui, "Storage Monitoring") && !shows(&ui, "PawniO Driver"));
    write(&mut ui, ADDRESS, "nas:9000");
    assert_eq!(external(&ui).as_deref(), Some("nas:9000"));
    click(&mut ui, EXTERNAL);
    assert_eq!(external(&ui), None);
    assert!(shows(&ui, "Storage Monitoring"));
}

/// Why LibreHardwareMonitor gives nothing, on the page of the settings and on the tree of
/// the Design page (`design_sensors.rs` is at its limit of lines).
#[test]
fn why_the_hardware_monitor_gives_nothing_is_said() {
    for page in [Page::Settings, Page::Design] {
        let dir = TempDir::new();
        let mut state = state(&dir, &["Desk"]);
        state.sensors.libre_note = Some("the helper is not there".to_owned());
        let mut ui = on_page(state, page, Fake::default());
        if page == Page::Design {
            click(&mut ui, "Libre");
        }
        assert!(shows(&ui, "the helper is not there"), "{page:?}");
    }
}
