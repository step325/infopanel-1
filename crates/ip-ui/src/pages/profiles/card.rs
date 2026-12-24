//! One card for each profile (`ProfilePageItemView.xaml`).

use eframe::egui::{self, Align2, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2};
use ip_model::Guid;

use crate::dialog::Dialog;
use crate::pages::Screen;
use crate::text::{dialogs, profiles as text};
use crate::widgets::tiles;
use crate::{Notice, PREVIEW_SIZE, UiError};

/// What a card shows of its profile.
struct Card {
    guid: Guid,
    name: String,
    triggers: Option<String>,
    active: bool,
}

/// What the user asked of a card.
enum Asked {
    Open,
    Active(bool),
    Export,
    Duplicate,
    Delete,
}

/// The largest rectangle with the shape of `picture` in the middle of `area`.
fn fitted(area: Rect, picture: Vec2) -> Rect {
    let scale = (area.width() / picture.x).min(area.height() / picture.y);
    Align2::CENTER_CENTER.align_size_within_rect(picture * scale, area)
}

/// The preview the program made last, or an empty area.
fn preview(ui: &mut Ui, screen: &mut Screen<'_>, card: &Card) -> bool {
    let size = Vec2::new(PREVIEW_SIZE[0] as f32, PREVIEW_SIZE[1] as f32);
    let (area, response) = ui.allocate_exact_size(size, Sense::click());
    let label = text::preview_of(&card.name);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, label.clone()));
    ui.painter()
        .rect_filled(area, 4.0, ui.visuals().extreme_bg_color);
    let frame = screen.state.previews.get(&card.guid);
    let pictures = &mut screen.view.pictures;
    if let Some(frame) = frame
        && let Some(texture) = pictures.texture(ui.ctx(), card.guid, frame)
    {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let place = fitted(area, texture.resolution_vec2());
        ui.painter()
            .image(texture.id(), place, whole, egui::Color32::WHITE);
    }
    response.clicked()
}

fn buttons(ui: &mut Ui, asked: &mut Option<Asked>) {
    ui.horizontal(|ui| {
        if ui.button(text::EXPORT).clicked() {
            *asked = Some(Asked::Export);
        }
        if ui.button(text::DUPLICATE).clicked() {
            *asked = Some(Asked::Duplicate);
        }
        if ui.button(text::DELETE).clicked() {
            *asked = Some(Asked::Delete);
        }
    });
}

fn draw(ui: &mut Ui, screen: &mut Screen<'_>, card: &Card) -> Option<Asked> {
    let selected = screen.state.selected() == Some(card.guid);
    let mut asked = None;
    ui.group(|ui| {
        ui.set_width(PREVIEW_SIZE[0] as f32);
        ui.vertical(|ui| {
            let picture = preview(ui, screen, card);
            let name = ui.selectable_label(selected, &card.name);
            if picture || name.clicked() {
                asked = Some(Asked::Open);
            }
            if let Some(triggers) = &card.triggers {
                ui.label(text::app_line(triggers));
            }
            let mut active = card.active;
            if ui.checkbox(&mut active, text::ACTIVE).changed() {
                asked = Some(Asked::Active(active));
            }
            if selected {
                buttons(ui, &mut asked);
            }
        });
    });
    asked
}

fn export(screen: &mut Screen<'_>, guid: Guid) {
    let Some(folder) = screen.backend.pick_folder() else {
        return;
    };
    match screen.state.export_profile(guid, &folder) {
        Ok(path) => {
            let message = path.display().to_string();
            screen
                .state
                .notify(Notice::success(text::EXPORTED, message));
        }
        Err(error) => screen.fail(text::EXPORT_FAILED, &error),
    }
}

fn act(screen: &mut Screen<'_>, guid: Guid, asked: Asked) {
    let done = match asked {
        Asked::Open => {
            screen.state.select(guid);
            screen.view.detail_open = true;
            Ok(())
        }
        Asked::Active(active) => screen.state.set_profile_active(guid, active),
        Asked::Duplicate => screen.state.duplicate_profile(guid).map(drop),
        Asked::Export => {
            export(screen, guid);
            Ok(())
        }
        Asked::Delete if screen.state.known_profiles().count() <= 1 => {
            screen.fail(text::CANNOT_DELETE, &UiError::LastProfile);
            Ok(())
        }
        Asked::Delete => {
            screen.view.dialog = Some(Dialog::Delete(guid));
            Ok(())
        }
    };
    if let Err(error) = done {
        screen.fail(dialogs::SAVE_FAILED, &error);
    }
}

pub(crate) fn list(ui: &mut Ui, screen: &mut Screen<'_>) {
    let cards: Vec<Card> = screen
        .state
        .known_profiles()
        .map(|profile| Card {
            guid: profile.guid,
            name: profile.name.clone(),
            triggers: profile
                .trigger_process_names
                .clone()
                .filter(|names| !names.is_empty()),
            active: profile.active,
        })
        .collect();
    screen.state.wanted_previews = cards.iter().map(|card| card.guid).collect();
    let mut asked = None;
    // The card with its frame and margins.
    let width = PREVIEW_SIZE[0] as f32 + 16.0;
    tiles(ui, width, &cards, |ui, card| {
        ui.push_id(card.guid, |ui| {
            if let Some(what) = draw(ui, screen, card) {
                asked = Some((card.guid, what));
            }
        });
    });
    if let Some((guid, what)) = asked {
        act(screen, guid, what);
    }
}
