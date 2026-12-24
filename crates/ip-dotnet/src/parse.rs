//! `double.TryParse(text, NumberStyles.Any, CultureInfo.InvariantCulture)` of .NET 8.

/// The currency symbol of the invariant culture.
const CURRENCY: char = '\u{a4}';

/// What has been met while reading, as in `Number.Parsing.cs`.
#[derive(Default)]
struct Seen {
    sign: bool,
    parenthesis: bool,
    currency: bool,
    negative: bool,
}

/// The white space .NET skips around a number.
fn is_white(c: char) -> bool {
    c == ' ' || ('\t'..='\r').contains(&c)
}

impl Seen {
    fn take_sign(&mut self, c: char) -> bool {
        if self.sign || !matches!(c, '+' | '-') {
            return false;
        }
        (self.sign, self.negative) = (true, c == '-');
        true
    }

    fn take_currency(&mut self, c: char) -> bool {
        let taken = c == CURRENCY && !self.currency;
        self.currency |= taken;
        taken
    }

    /// Signs, parentheses, currency and spaces before the digits.
    fn leading<'a>(&mut self, mut rest: &'a str) -> &'a str {
        while let Some(c) = rest.chars().next() {
            // After a sign, a space ends the number unless a currency came first.
            let space = is_white(c) && (!self.sign || self.currency);
            if !space && !self.take_sign(c) && !self.take_currency(c) {
                if c != '(' || self.sign {
                    break;
                }
                (self.sign, self.parenthesis, self.negative) = (true, true, true);
            }
            rest = &rest[c.len_utf8()..];
        }
        rest
    }

    /// The same things after the digits.
    fn trailing<'a>(&mut self, mut rest: &'a str) -> &'a str {
        while let Some(c) = rest.chars().next() {
            if !is_white(c) && !self.take_sign(c) && !self.take_currency(c) {
                if c != ')' || !self.parenthesis {
                    break;
                }
                self.parenthesis = false;
            }
            rest = &rest[c.len_utf8()..];
        }
        rest
    }
}

/// The digits, with their decimal point and without the group separators, put in `plain`.
fn mantissa<'a>(mut rest: &'a str, plain: &mut String) -> Option<&'a str> {
    let (mut digits, mut point) = (false, false);
    while let Some(c) = rest.chars().next() {
        match c {
            '0'..='9' => (digits, _) = (true, plain.push(c)),
            '.' if !point => (point, _) = (true, plain.push(c)),
            ',' if digits && !point => {}
            _ => break,
        }
        rest = &rest[1..];
    }
    digits.then_some(rest)
}

/// `e`, a sign and digits; without a digit the `e` is not part of the number.
fn exponent<'a>(rest: &'a str, plain: &mut String) -> &'a str {
    let Some(after) = rest.strip_prefix(['e', 'E']) else {
        return rest;
    };
    let unsigned = after.strip_prefix(['+', '-']).unwrap_or(after);
    let count = unsigned.bytes().take_while(u8::is_ascii_digit).count();
    if count == 0 {
        return rest;
    }
    let end = after.len() - unsigned.len() + count;
    plain.push('e');
    plain.push_str(&after[..end]);
    &after[end..]
}

fn number(text: &str) -> Option<f64> {
    let mut seen = Seen::default();
    let mut plain = String::new();
    let rest = mantissa(seen.leading(text), &mut plain)?;
    let rest = seen.trailing(exponent(rest, &mut plain));
    // .NET accepts trailing NUL characters.
    if seen.parenthesis || !rest.bytes().all(|b| b == 0) {
        return None;
    }
    let value: f64 = plain.parse().ok()?;
    Some(if seen.negative { -value } else { value })
}

/// The names .NET accepts when the text is not a number.
fn symbol(text: &str) -> Option<f64> {
    let text = text.trim_matches(is_white);
    let (name, negative) = match text.strip_prefix(['+', '-']) {
        Some(name) => (name, text.starts_with('-')),
        None => (text, false),
    };
    if name.eq_ignore_ascii_case("nan") {
        return Some(f64::NAN);
    }
    let infinity = name.eq_ignore_ascii_case("infinity");
    infinity.then(|| {
        if negative {
            -f64::INFINITY
        } else {
            f64::INFINITY
        }
    })
}

/// The number in `text` as `double.TryParse` reads it with `NumberStyles.Any` under the
/// invariant culture: spaces, a sign at either end or parentheses, the currency sign,
/// group separators and an exponent. `None` where it returns `false`.
pub fn parse_number_any(text: &str) -> Option<f64> {
    number(text).or_else(|| symbol(text))
}
