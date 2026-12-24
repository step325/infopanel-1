use std::collections::HashSet;
use std::time::Duration;

use ip_model::{Guid, ImageType};
use ip_ui::PictureSource;

use super::rules::{Rotation, element, fit};

mod kept;

fn card(number: u8) -> Guid {
    Guid::from_bytes([number; 16])
}

/// `ProfilePreviewCoordinator`: new cards at once, then three in turn every 500 ms.
#[test]
fn the_cards_are_drawn_at_once_and_then_three_in_turn() {
    let wanted: Vec<Guid> = (1..=5).map(card).collect();
    let mut rotation = Rotation::default();
    let mut drawn = HashSet::new();
    let at = Duration::from_millis;
    assert_eq!(rotation.due(&wanted, &drawn, at(0)), wanted);
    drawn.extend(wanted.iter().copied());
    assert!(rotation.due(&wanted, &drawn, at(499)).is_empty());
    assert_eq!(
        rotation.due(&wanted, &drawn, at(500)),
        [card(4), card(5), card(1)]
    );
    assert_eq!(
        rotation.due(&wanted, &drawn, at(1000)),
        [card(2), card(3), card(4)]
    );
    assert!(rotation.due(&[], &drawn, at(2000)).is_empty());
}

#[test]
fn a_picture_fits_its_box_and_is_never_enlarged() {
    assert_eq!(fit(520.0, 150.0, [260, 150]), 0.5);
    assert_eq!(fit(100.0, 600.0, [260, 150]), 0.25);
    assert_eq!(fit(10.0, 10.0, [260, 150]), 1.0);
}

#[test]
fn a_source_is_shown_by_an_element_of_its_kind() {
    let asset = element(&PictureSource::Asset("a.png".to_owned())).image;
    assert!(asset.relative_path);
    assert_eq!(asset.file_path.as_deref(), Some("a.png"));
    let file = element(&PictureSource::File("/x/a.png".to_owned())).image;
    assert!(!file.relative_path);
    let web = element(&PictureSource::Address("https://h/a.png".to_owned())).image;
    assert_eq!(web.image_type, ImageType::Url);
    let stream = element(&PictureSource::Address("rtsp://h/live".to_owned())).image;
    assert_eq!(stream.image_type, ImageType::Rtsp);
    assert_eq!(stream.rtsp_url.as_deref(), Some("rtsp://h/live"));
}
