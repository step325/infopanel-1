//! XML text written for simple types, against what XmlSerializer wrote (observed).

mod common;

use ip_dotnet::xml::{write_bool, write_f32, write_f64};

#[test]
fn floating_point_text_matches_the_oracle() {
    let mut wrong = Vec::new();
    for row in common::rows("xml_write.tsv") {
        let written = match row[0].as_str() {
            "d" => write_f64(common::double(&row[1])),
            _ => write_f32(common::float(&row[1])),
        };
        if written != row[2] {
            wrong.push(format!("{} {}: {written} != {}", row[0], row[1], row[2]));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
}

#[test]
fn booleans_are_lower_case() {
    assert_eq!((write_bool(true), write_bool(false)), ("true", "false"));
}
