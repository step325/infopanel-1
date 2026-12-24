//! `parse_number_any` against `double.TryParse(text, NumberStyles.Any, InvariantCulture)`
//! of .NET 8 (`tools/oracle/eval`, observed).
#![allow(clippy::unwrap_used)]

use ip_dotnet::parse_number_any;

const TABLE: &str = include_str!("data/parse_any.tsv");

fn unescape(field: &str) -> String {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next().unwrap() {
            't' => '\t',
            'n' => '\n',
            'r' => '\r',
            'v' => '\u{b}',
            'f' => '\u{c}',
            '0' => '\0',
            other => other,
        });
    }
    out
}

#[test]
fn texts_are_read_like_dotnet_with_any_style() {
    let mut read = 0;
    for line in TABLE.split('\n').skip(1).filter(|line| !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let input = unescape(fields[0]);
        // The text of a NaN does not keep its bits: any NaN will do.
        let bits = |value: f64| if value.is_nan() { 1 } else { value.to_bits() };
        let expected = (fields[1] == "1").then(|| bits(fields[2].parse().unwrap()));
        let got = parse_number_any(&input).map(bits);
        assert_eq!(got, expected, "{input:?}");
        read += 1;
    }
    assert!(read > 3000, "{read}");
}
