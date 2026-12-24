//! The canvas: the picture of the profile made by the program, with what the editor
//! draws over it, and the pointer handed to `ip-editor`.

mod input;
mod overlay;

use eframe::egui::{
    Color32, Pos2, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use ip_model::Guid;

use crate::pages::Screen;
use crate::text::design as text;

pub(super) use input::release;

const ZOOM_STEP: f32 = 1.25;
const ZOOM_RANGE: (f32, f32) = (0.1, 8.0);

/// How large a profile is drawn so that the whole of it fits.
fn fit(room: Vec2, size: Vec2) -> f32 {
    let scale = (room.x / size.x).min(room.y / size.y);
    scale.clamp(ZOOM_RANGE.0, ZOOM_RANGE.1)
}

fn zoom_bar(ui: &mut Ui, screen: &mut Screen<'_>, current: f32) {
    let zoom = &mut screen.view.design.zoom;
    ui.horizontal(|ui| {
        let held = |value: f32| Some(value.clamp(ZOOM_RANGE.0, ZOOM_RANGE.1));
        if ui.button(text::ZOOM_OUT).clicked() {
            *zoom = held(current / ZOOM_STEP);
        }
        if ui.button(text::ZOOM_IN).clicked() {
            *zoom = held(current * ZOOM_STEP);
        }
        if ui.button(text::ZOOM_ACTUAL).clicked() {
            *zoom = Some(1.0);
        }
        if ui.button(text::ZOOM_FIT).clicked() {
            *zoom = None;
        }
        ui.label(format!("{:.0}%", current * 100.0));
    });
}

/// The picture, or a plain sheet while the program has not made one.
fn background(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_gray(40));
    let Some(frame) = screen.state.canvas.get(&guid) else {
        return;
    };
    let picture = &mut screen.view.design.picture;
    if let Some(texture) = picture.texture(ui.ctx(), &guid, frame) {
        let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        painter.image(texture.id(), rect, whole, Color32::WHITE);
    }
}

fn surface(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, size: Vec2, zoom: f32) {
    let (rect, response) = ui.allocate_exact_size(size * zoom, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, text::CANVAS));
    // The wheel with Ctrl, or two fingers.
    let pinch = ui.input(|input| input.zoom_delta());
    if response.contains_pointer() && pinch != 1.0 {
        let wanted = (zoom * pinch).clamp(ZOOM_RANGE.0, ZOOM_RANGE.1);
        screen.view.design.zoom = Some(wanted);
    }
    input::forward(ui, screen, &response, guid, zoom);
    background(ui, screen, guid, rect);
    overlay::paint(ui, screen, guid, rect, zoom);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    screen.state.wanted_canvas = Some(guid);
    let Some(profile) = screen.state.profile(&guid) else {
        return;
    };
    let size = vec2(profile.width.max(1) as f32, profile.height.max(1) as f32);
    // The line of the zoom takes a little of the height.
    let room = ui.available_size() - vec2(0.0, 32.0);
    let zoom = screen.view.design.zoom;
    let zoom = zoom.unwrap_or_else(|| fit(room, size));
    zoom_bar(ui, screen, zoom);
    ScrollArea::both()
        .auto_shrink(false)
        .show(ui, |ui| surface(ui, screen, guid, size, zoom));
}
