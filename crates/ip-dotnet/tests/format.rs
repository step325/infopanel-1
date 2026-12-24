//! double.ToString(format, culture) against .NET 8 with ICU (observed).

// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]

mod common;

use std::borrow::Cow;

use ip_dotnet::{Culture, NumberFormat, format_number};

/// hi-IN and sv-SE are built by hand, as the application will do for the system locale.
fn culture(name: &str) -> Culture {
    match name {
        "" => Culture::INVARIANT,
        "en-US" => Culture::EN_US,
        "it-IT" => Culture::IT_IT,
        "de-DE" => Culture::DE_DE,
        "fr-FR" => Culture::FR_FR,
        "hi-IN" => Culture {
            group_sizes: Cow::Owned(vec![3, 2]),
            ..Culture::EN_US
        },
        "sv-SE" => Culture {
            decimal_separator: Cow::Owned(",".into()),
            group_separator: Cow::Owned("\u{a0}".into()),
            negative_sign: Cow::Owned("\u{2212}".into()),
            negative_infinity: Cow::Owned("\u{2212}\u{221e}".into()),
            ..Culture::EN_US
        },
        other => panic!("no culture {other}"),
    }
}

#[test]
fn every_culture_matches_the_oracle_description() {
    for row in common::rows("cultures.tsv") {
        let c = culture(&row[0]);
        let sizes: Vec<String> = c.group_sizes.iter().map(u8::to_string).collect();
        let ours = [
            c.decimal_separator.to_string(),
            c.group_separator.to_string(),
            sizes.join(","),
            c.negative_sign.to_string(),
            c.decimal_digits.to_string(),
            c.nan.to_string(),
            c.positive_infinity.to_string(),
            c.negative_infinity.to_string(),
        ];
        assert_eq!(ours.as_slice(), &row[1..9], "culture {:?}", row[0]);
        assert_eq!(row[9], "1", "only the -n negative pattern is supported");
    }
}

#[test]
fn formatting_matches_the_oracle() {
    let rows = common::rows("format.tsv");
    let formats: Vec<NumberFormat> = rows[0][2..].iter().map(|f| f.parse().unwrap()).collect();
    let mut wrong = Vec::new();
    for row in &rows[1..] {
        let (culture, value) = (culture(&row[0]), common::double(&row[1]));
        for (i, format) in formats.iter().enumerate() {
            let ours = format_number(value, format, &culture);
            if ours != row[i + 2] {
                wrong.push(format!(
                    "{:?} {value:e} {}: {ours} != {}",
                    row[0],
                    rows[0][i + 2],
                    row[i + 2]
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
}

/// Deduced, not observed: these are refused rather than formatted differently from .NET.
#[test]
fn formats_the_application_cannot_produce_are_rejected() {
    for pattern in [
        "", "#,##0", "0,0", "#", "#.0", "0.0 MB", "X2", "G", "F-1", "0.0.0",
    ] {
        assert!(pattern.parse::<NumberFormat>().is_err(), "{pattern:?}");
    }
}

/// Precisions past the 1074 decimals a double can have, where .NET pads with zeros, and
/// past the 999999999 where it throws (both observed).
#[test]
fn very_long_precisions_match_the_oracle() {
    for row in common::rows("format_long.tsv") {
        let (format, value) = (row[0].parse::<NumberFormat>(), common::double(&row[1]));
        let Ok(length) = row[2].parse::<usize>() else {
            assert!(format.is_err(), "{}", row[0]);
            continue;
        };
        let ours = format_number(value, &format.unwrap(), &Culture::INVARIANT);
        assert_eq!(ours.len(), length, "{} {value:e}", row[0]);
        assert_eq!(ours.trim_end_matches('0'), row[3], "{} {value:e}", row[0]);
    }
}

/// The variants are public: a precision that did not come through `parse` must not panic.
#[test]
fn a_precision_set_by_hand_does_not_panic() {
    let text = format_number(1.5, &NumberFormat::Fixed(Some(70_000)), &Culture::INVARIANT);
    assert_eq!(text.len(), 70_002);
}
