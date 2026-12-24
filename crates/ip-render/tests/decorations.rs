//! What is drawn over the items only when asked for, and the odd values of shapes that
//! the oracle scenes do not hold.

#![allow(clippy::unwrap_used, clippy::panic)]

mod chart_common;
mod common;
mod image_common;

use std::time::Duration;

use chart_common::snapshot;
use common::context;
use ip_eval::Locale;
use ip_model::{DisplayItem, GradientType, GroupItem, GuideItem, HttpImageItem, ImageItem};
use ip_model::{ItemId, Profile, SensorImageItem, SensorType};
use ip_model::{ShapeItem, ShapeType};
use ip_render::{Decorations, Grid, RenderError, Rendered, Renderer, Selection};
use ip_sensors::{Snapshot, Value};

fn profile() -> Profile {
    Profile {
        width: 100,
        height: 40,
        background_color: "#FF000000".to_owned(),
        ..Profile::default()
    }
}

fn draw(items: &[DisplayItem], decorations: &Decorations<'_>) -> Rendered {
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    Renderer::new()
        .render_decorated(&profile(), items, &context(&snapshot, &locale), decorations)
        .unwrap()
}

fn pixels(items: &[DisplayItem], decorations: &Decorations<'_>) -> Vec<u8> {
    let rendered = draw(items, decorations);
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    rendered.frame.data().to_vec()
}

fn plain(items: &[DisplayItem]) -> Vec<u8> {
    pixels(items, &Decorations::default())
}

fn shape() -> ShapeItem {
    let mut shape = ShapeItem {
        width: 20,
        height: 20,
        show_frame: false,
        show_gradient: false,
        gradient_animation_speed: 0,
        ..ShapeItem::default()
    };
    (shape.base.x, shape.base.y) = (10, 10);
    shape
}

fn selecting<'a>(items: &'a [ItemId], grid: Option<Grid<'a>>) -> Decorations<'a> {
    Decorations {
        selection: Some(Selection {
            items,
            color: "#FF00FF00",
            grid,
        }),
        ..Decorations::default()
    }
}

const GRID: Grid<'static> = Grid {
    spacing: 8.0,
    color: "#FF808080",
};

#[test]
fn guides_are_drawn_only_when_asked_for() {
    let mut guide = GuideItem::default();
    (guide.base.x, guide.base.y) = (50, 20);
    let items = [DisplayItem::Guide(guide)];
    assert_eq!(plain(&items), plain(&[]));
    let asked = Decorations {
        guides: true,
        ..Decorations::default()
    };
    assert_ne!(pixels(&items, &asked), plain(&[]));
}

#[test]
fn grid_and_rectangles_need_a_selected_item_that_is_drawn() {
    let item = shape();
    let id = [item.base.id];
    let shown = [DisplayItem::Shape(item.clone())];
    assert_ne!(pixels(&shown, &selecting(&id, None)), plain(&shown));
    assert_ne!(pixels(&shown, &selecting(&id, Some(GRID))), plain(&shown));
    assert_eq!(pixels(&shown, &selecting(&[], Some(GRID))), plain(&shown));
    let mut hidden = item;
    hidden.base.hidden = true;
    let hidden = [DisplayItem::Shape(hidden)];
    let decorated = pixels(&hidden, &selecting(&id, Some(GRID)));
    assert_eq!(decorated, plain(&hidden));
}

#[test]
fn a_selected_group_has_no_rectangle_of_its_own() {
    let group = GroupItem {
        items: vec![DisplayItem::Shape(shape())],
        ..GroupItem::default()
    };
    let id = [group.base.id];
    let items = [DisplayItem::Group(group)];
    assert_eq!(pixels(&items, &selecting(&id, Some(GRID))), plain(&items));
}

#[test]
fn a_grid_without_spacing_is_not_drawn_and_one_without_color_is_reported() {
    let item = shape();
    let id = [item.base.id];
    let items = [DisplayItem::Shape(item)];
    let marks = pixels(&items, &selecting(&id, None));
    for spacing in [0.0, -5.0, f32::NAN] {
        let grid = Grid { spacing, ..GRID };
        assert_eq!(pixels(&items, &selecting(&id, Some(grid))), marks);
    }
    let grid = Grid {
        color: "nope",
        ..GRID
    };
    let rendered = draw(&items, &selecting(&id, Some(grid)));
    assert_eq!(rendered.frame.data(), marks);
    let [failure] = rendered.failures.as_slice() else {
        panic!("{:?}", rendered.failures);
    };
    assert_eq!(failure.name, "grid");
    assert_eq!(failure.error, RenderError::Color("nope".to_owned()));
}

/// Deduced: the C# refuses a file with a kind it does not know.
#[test]
fn an_unknown_shape_is_nothing_and_an_unknown_gradient_a_plain_color_deduced() {
    let mut unknown = shape();
    unknown.shape_type = ShapeType::Unknown("Cube".to_owned());
    assert_eq!(plain(&[DisplayItem::Shape(unknown)]), plain(&[]));
    let mut odd = shape();
    odd.show_gradient = true;
    odd.gradient_type = GradientType::Unknown("Wave".to_owned());
    let solid = plain(&[DisplayItem::Shape(shape())]);
    assert_eq!(plain(&[DisplayItem::Shape(odd)]), solid);
}

/// Deduced from `PanelDraw`, which returns before the mark for a picture of no size, but
/// only breaks out of its branch for one out of range (as without a sensor): the grid shows.
#[test]
fn a_picture_of_no_size_gets_no_rectangle_unless_out_of_range_deduced() {
    let mut image = ImageItem::default();
    (image.base.x, image.base.y) = (20, 20);
    image.image.height = 10;
    let id = [image.base.id];
    let items = [DisplayItem::Image(image)];
    assert_eq!(pixels(&items, &selecting(&id, Some(GRID))), plain(&items));
    let unseen = SensorImageItem::default();
    let id = [unseen.base.id];
    let items = [DisplayItem::SensorImage(unseen)];
    assert_ne!(pixels(&items, &selecting(&id, Some(GRID))), plain(&items));
}

/// Its size is that of the picture at the address its sensor says.
#[test]
fn the_rectangle_of_a_web_picture_follows_the_address_of_its_sensor() {
    let web = image_common::Web::default();
    web.serve("http://test/red", image_common::solid(image_common::RED));
    let mut renderer = Renderer::new();
    renderer.set_network(std::sync::Arc::new(web));
    let mut item = HttpImageItem::default();
    (item.base.x, item.base.y) = (10, 10);
    item.binding.sensor_type = SensorType::Plugin;
    item.binding.plugin_sensor_id = "address".to_owned();
    // Scaled to 20 by 20 from the 4 by 4 of the picture.
    item.image.scale = 500;
    let id = [item.base.id];
    let items = [DisplayItem::HttpImage(item)];
    let address = Value::Text("http://test/red".into());
    let readings = snapshot([("address".to_owned(), address)]);
    let locale = Locale::INVARIANT;
    let frame_context = context(&readings, &locale);
    let mut draw = |decorations: &Decorations<'_>| {
        let rendered = renderer
            .render_decorated(&profile(), &items, &frame_context, decorations)
            .unwrap();
        assert!(renderer.wait_for_images(Duration::from_secs(20)));
        rendered.frame.data().to_vec()
    };
    draw(&Decorations::default());
    let unmarked = draw(&Decorations::default());
    let marked = draw(&selecting(&id, None));
    // The right side of the rectangle is 20 pixels from the left one.
    let at = |data: &[u8], x: usize| data[(20 * 100 + x) * 4 + 1];
    assert_eq!((at(&unmarked, 30), at(&unmarked, 10)), (0, 0));
    assert_eq!((at(&marked, 30), at(&marked, 20)), (255, 0));
}
