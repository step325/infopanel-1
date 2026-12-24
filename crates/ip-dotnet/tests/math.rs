//! Math.Round and the truncating casts of .NET 8 on x64 (observed).

mod common;

use ip_dotnet::math::{round_away, round_digits, round_even, to_i32, to_i64, to_u8};

#[test]
fn rounding_and_casts_match_the_oracle() {
    let mut wrong = Vec::new();
    for row in common::rows("math.tsv") {
        let value = common::double(&row[0]);
        let digits = |d| round_digits(value, d).unwrap();
        let rounded = [
            round_even(value),
            digits(1),
            digits(2),
            digits(15),
            round_away(value),
        ];
        for (i, ours) in rounded.into_iter().enumerate() {
            if !common::same(ours, common::double(&row[i + 1])) {
                wrong.push(format!("round #{i} of {value:e}: {ours:e}"));
            }
        }
        let casts = [
            to_i32(value).to_string(),
            to_i64(value).to_string(),
            to_u8(value).to_string(),
        ];
        if casts.as_slice() != &row[6..9] {
            wrong.push(format!("casts of {value:e}: {casts:?} != {:?}", &row[6..9]));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
}

/// Deduced: .NET throws ArgumentOutOfRangeException above fifteen digits.
#[test]
fn more_than_fifteen_digits_is_refused() {
    assert_eq!(round_digits(1.0, 16), None);
}
