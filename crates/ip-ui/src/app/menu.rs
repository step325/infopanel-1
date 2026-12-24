//! The side menu (`MainWindow.xaml:50-152`).

use eframe::egui::{Align, Layout, Panel, Ui};

use crate::text::menu;
use crate::window::stays;
use crate::{AppState, Change, Page};

const OPEN_WIDTH: f32 = 150.0;
const CLOSED_WIDTH: f32 = 44.0;

fn entry(ui: &mut Ui, state: &mut AppState, page: Page) {
    let open = state.settings.ui.is_pane_open;
    let label = if open { page.title() } else { page.short() };
    let mut response = ui.selectable_label(state.page() == page, label);
    if !open {
        response = response.on_hover_text(page.title());
    }
    if response.clicked() {
        state.go_to(page);
    }
}

pub(crate) fn show(ui: &mut Ui, state: &mut AppState) {
    let open = state.settings.ui.is_pane_open;
    let width = if open { OPEN_WIDTH } else { CLOSED_WIDTH };
    Panel::left("menu")
        .resizable(false)
        .exact_size(width)
        .show(ui, |ui| {
            let toggle = if open {
                menu::CLOSE_MENU
            } else {
                menu::OPEN_MENU
            };
            if ui.button(toggle).clicked() {
                state.settings.ui.is_pane_open = !open;
                state.record(Change::Settings);
            }
            ui.add_space(8.0);
            for page in Page::MAIN {
                entry(ui, state, page);
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                // Closing only minimizes then: with no icon this is the way out.
                let tray = state.tray_available;
                let trapped = !tray && stays(&state.settings.ui, state.overlays_shown, tray);
                if trapped && ui.button(menu::EXIT).clicked() {
                    state.exit();
                }
                for page in Page::FOOTER.into_iter().rev() {
                    entry(ui, state, page);
                }
            });
        });
}
