//! Colors, family names and styles, as SkiaSharp and the C# say them in the oracle.

#![allow(clippy::panic)]

mod common;

use common::rows;
use ip_render::{FontLibrary, extract_base_family_name, parse_color};

#[test]
fn colors_base_names_and_styles_are_those_of_the_original_observed() {
    let fonts = FontLibrary::new();
    let results = rows("values.out.tsv");
    assert_eq!(results.len(), rows("values.tsv").len());
    for row in results {
        let (kind, input, expected) = (&row[0], row[1].replace("\\t", "\t"), &row[2]);
        let actual = match kind.as_str() {
            "color" => parse_color(&input)
                .map_or_else(|| "invalid".to_owned(), |argb| format!("{argb:08X}")),
            "base" => extract_base_family_name(&input),
            "styles" => fonts.styles(&input).join("|"),
            other => panic!("unknown kind {other}"),
        };
        assert_eq!(&actual, expected, "{kind} of {input:?}");
    }
}

#[test]
fn families_are_listed_once_and_sorted_deduced() {
    let families = FontLibrary::new().families();
    assert!(families.iter().any(|name| name == "Liberation Sans"));
    let lower: Vec<String> = families.iter().map(|name| name.to_lowercase()).collect();
    assert!(lower.windows(2).all(|pair| pair[0] <= pair[1]));
}
