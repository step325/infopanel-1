use ip_model::ShapeType;

use super::{Area, outline};

const AREA: Area = Area {
    x: 1,
    y: 2,
    width: 11,
    height: 9,
};

#[test]
fn an_odd_side_has_an_integer_centre() {
    assert_eq!(AREA.centre(), (6, 6));
}

/// Deduced from `SkPath::addRoundRect`.
#[test]
fn a_capsule_of_negative_radius_is_nothing_deduced() {
    assert!(outline(&ShapeType::Capsule, AREA, -1).is_empty());
    assert!(!outline(&ShapeType::Capsule, AREA, 0).is_empty());
}

#[test]
fn a_kind_nobody_knows_has_no_outline() {
    let unknown = ShapeType::Unknown("Cube".to_owned());
    assert!(outline(&unknown, AREA, 3).is_empty());
}
