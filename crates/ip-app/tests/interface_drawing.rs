//! The drawing seen from the main window: previews, canvas, the pictures of the panels
//! and the band of the figures. A file beside `interface.rs`, which is about windows
//! and files.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod windows_fake;

use std::fs;

use common::{DEMO, Scratch, wiring};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid};
use ip_ui::{Backend, Page};
use windows_fake::{Window, demo, frame, play, until};

/// CFG-54, 03-64: the cards get their previews, at the size they are shown.
#[test]
fn the_cards_of_the_profiles_get_their_previews() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, _| {
        let id = demo(window);
        window.state_mut().state_mut().go_to(Page::Profiles);
        until(window, "no preview", |state| {
            state.previews.contains_key(&id)
        });
        let preview = &window.state().state().previews[&id];
        // 640 by 360 within 260 by 150.
        assert_eq!((preview.width(), preview.height()), (260, 146));
    });
}

/// The element of that name in the session of a profile.
fn named(window: &Window, id: Guid, name: &str) -> (ItemId, DisplayItem) {
    let session = &window.state().state().sessions[&id];
    let found = session
        .nodes()
        .iter()
        .find(|node| node.item().base().is_some_and(|base| base.name == name));
    found.map(|node| (node.id(), node.item().clone())).unwrap()
}

/// Where the drawing says an element is, once it has drawn it.
fn measured_corner(window: &mut Window, item: &DisplayItem) -> (f32, f32) {
    let started = std::time::Instant::now();
    loop {
        if let Some(found) = window.state().backend().measure(&Default::default(), item) {
            return (found.left, found.top);
        }
        assert!(started.elapsed() < windows_fake::LIMIT, "not measured");
        frame(window);
    }
}

/// CFG-35, 10.1: the canvas reads the frame the drawing shares and asks the drawing
/// where the elements are; an element the editor moves arrives without the file.
#[test]
fn the_canvas_is_drawn_and_measured_and_follows_the_editor_without_the_file() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let items = scratch.path().join(format!("data/profiles/{DEMO}.xml"));
    let written = fs::read(&items).unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        let id = demo(window);
        let state = window.state_mut().state_mut();
        state.select(id);
        state.go_to(Page::Design);
        until(window, "no canvas", |state| state.canvas.contains_key(&id));
        let canvas = &window.state().state().canvas[&id];
        assert_eq!((canvas.width(), canvas.height()), (640, 360));
        let (star, item) = named(window, id, "star");
        assert_eq!(measured_corner(window, &item), (560.0, 190.0));
        let before = seen.picture();
        let session = window.state_mut().state_mut().sessions.get_mut(&id);
        let moved = session
            .unwrap()
            .update_item(star, std::time::Instant::now(), |item| {
                if let ip_model::DisplayItem::Shape(shape) = item {
                    shape.base.x = 40;
                    shape.width = 400;
                    shape.height = 300;
                }
            });
        assert!(moved);
        let started = std::time::Instant::now();
        while seen.picture().data() == before.data() {
            assert!(
                started.elapsed() < windows_fake::LIMIT,
                "the window did not change"
            );
            frame(window);
        }
    });
    // Nobody pressed "Save".
    assert_eq!(fs::read(&items).unwrap(), written);
}

/// UI-59, 10-15, 03-05: the band is on the overlay window and nowhere else.
#[test]
fn the_figures_are_on_the_overlay_and_not_on_the_canvas() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    let list = scratch.path().join("data/profiles.xml");
    let text = fs::read_to_string(&list).unwrap();
    fs::write(
        &list,
        text.replace("</Profile>", "<ShowFps>true</ShowFps></Profile>"),
    )
    .unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        let id = demo(window);
        let state = window.state_mut().state_mut();
        state.select(id);
        state.go_to(Page::Design);
        until(window, "no canvas", |state| state.canvas.contains_key(&id));
        // The corner where the band is written.
        let corner = |data: &[u8]| data[..640 * 4 * 8].to_vec();
        let started = std::time::Instant::now();
        loop {
            let overlay = seen.picture();
            let canvas = &window.state().state().canvas[&id];
            if corner(overlay.data()) != corner(canvas.data()) {
                break;
            }
            assert!(started.elapsed() < windows_fake::LIMIT, "no band");
            frame(window);
        }
    });
}

/// The pictures of the property panels are drawn for the panel on the screen.
#[test]
fn the_picture_of_the_selected_image_is_drawn() {
    let scratch = Scratch::new();
    let wiring = wiring(&scratch);
    play(&wiring, |window, _| {
        let id = demo(window);
        let state = window.state_mut().state_mut();
        state.select(id);
        state.go_to(Page::Design);
        frame(window);
        let state = window.state_mut().state_mut();
        let session = state.sessions.get_mut(&id).unwrap();
        let picture = session.nodes().iter().find(|node| {
            node.item()
                .base()
                .is_some_and(|base| base.name == "picture")
        });
        let picture = picture.unwrap().id();
        session.select(picture);
        until(window, "no picture", |state| !state.thumbnails.is_empty());
        let state = window.state().state();
        let (wanted, drawn) = state.thumbnails.iter().next().unwrap();
        assert!(drawn.width() <= wanted.size[0] && drawn.height() <= wanted.size[1]);
    });
}
