//! The web server and the data folder.

use std::net::Ipv4Addr;

use eframe::egui::Ui;

use crate::pages::Screen;
use crate::text::settings as text;
use crate::widgets::{choice, help, section, switch};

/// `SettingsPage.xaml.cs:54-63`.
const PORTS: [i32; 10] = [80, 81, 2020, 8000, 8008, 8080, 8081, 8088, 10000, 10001];
/// `SettingsPage.xaml.cs:65-73`.
const RATES: [i32; 9] = [16, 33, 50, 66, 100, 200, 300, 500, 1000];

/// This computer alone, then the addresses of its adapters without the ones a system
/// gives itself (`SettingsPage.xaml.cs:31-52`).
pub(crate) fn listed(addresses: &[Ipv4Addr]) -> Vec<String> {
    let usable = addresses
        .iter()
        .filter(|address| !address.is_link_local() && !address.is_loopback());
    let local = std::iter::once(Ipv4Addr::LOCALHOST);
    local
        .chain(usable.copied())
        .map(|a| a.to_string())
        .collect()
}

fn server(ui: &mut Ui, screen: &mut Screen<'_>) {
    let addresses = screen.view.addresses.clone();
    let server = &mut screen.state.settings.web_server;
    let ip = addresses.into_iter().map(|a| (a.clone(), a));
    let shown = server.listen_ip.clone();
    choice(ui, text::LISTEN_IP, &mut server.listen_ip, shown, ip);
    help(ui, text::LISTEN_IP_HELP);
    let ports = PORTS.map(|port| (port, port.to_string()));
    let shown = server.listen_port.to_string();
    choice(ui, text::LISTEN_PORT, &mut server.listen_port, shown, ports);
    help(ui, text::LISTEN_PORT_HELP);
    let rates = RATES.map(|rate| (rate, rate.to_string()));
    let shown = server.refresh_rate.to_string();
    choice(
        ui,
        text::REFRESH_RATE,
        &mut server.refresh_rate,
        shown,
        rates,
    );
    help(ui, text::REFRESH_RATE_HELP);
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    section(ui, text::REMOTE);
    let enabled = &mut screen.state.settings.web_server.enabled;
    switch(ui, enabled, text::WEB_SERVER, text::WEB_SERVER_HELP);
    let off = !*enabled;
    ui.add_enabled_ui(off, |ui| server(ui, screen));
    section(ui, text::MISC);
    ui.label(text::APP_DATA);
    if ui.button(text::OPEN_FOLDER).clicked() {
        screen.backend.open_folder(screen.state.store.dir().root());
    }
    help(ui, text::APP_DATA_HELP);
}
