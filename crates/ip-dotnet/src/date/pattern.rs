use crate::DateFormatError;

/// Most decimals of a second: one tick is the seventh.
const MAX_FRACTION: usize = 7;

/// One element of a custom pattern.
pub(super) enum Token {
    Literal(char),
    /// `h`; the number is how many digits are padded to, at most two.
    Hour12(usize),
    Hour24(usize),
    Minute(usize),
    Second(usize),
    /// `f` or, when `trim` is set, `F`.
    Fraction {
        digits: usize,
        trim: bool,
    },
    /// `t` writes only the first character of AM or PM.
    Designator {
        initial_only: bool,
    },
    Day(usize),
    DayName {
        abbreviated: bool,
    },
    Month(usize),
    MonthName {
        abbreviated: bool,
        genitive: bool,
    },
    Year(usize),
    Era,
    /// `z`, `zz` or `zzz`.
    Offset(usize),
    /// `K`.
    RoundTripOffset,
    TimeSeparator,
    DateSeparator,
}

/// Splits a custom pattern, refusing what `DateTimeFormat.FormatCustomized` refuses.
pub(super) fn parse(pattern: &str) -> Result<Vec<Token>, DateFormatError> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        index += match chars[index] {
            '\'' | '"' => quoted(&chars[index..], &mut tokens)?,
            '\\' => {
                let next = chars.get(index + 1);
                tokens.push(Token::Literal(
                    *next.ok_or(DateFormatError::TrailingBackslash)?,
                ));
                2
            }
            '%' => percent(chars.get(index + 1), &mut tokens)?,
            _ => specifier(&chars, index, &mut tokens)?,
        };
    }
    Ok(tokens)
}

/// Reads a quoted text, whose opening quote comes first; returns the length used.
fn quoted(chars: &[char], tokens: &mut Vec<Token>) -> Result<usize, DateFormatError> {
    let mut index = 1;
    while let Some(&c) = chars.get(index) {
        index += 1;
        if c == chars[0] {
            return Ok(index);
        }
        if c == '\\' {
            let next = chars.get(index);
            tokens.push(Token::Literal(
                *next.ok_or(DateFormatError::TrailingBackslash)?,
            ));
            index += 1;
        } else {
            tokens.push(Token::Literal(c));
        }
    }
    Err(DateFormatError::UnterminatedQuote)
}

/// `%x` is `x` read as a custom pattern of its own.
fn percent(next: Option<&char>, tokens: &mut Vec<Token>) -> Result<usize, DateFormatError> {
    match next {
        None | Some('%') => Err(DateFormatError::MisplacedPercent),
        Some(&c) => {
            tokens.extend(parse(c.encode_utf8(&mut [0; 4]))?);
            Ok(2)
        }
    }
}

/// Reads a run of one repeated character; returns the length used.
fn specifier(
    chars: &[char],
    index: usize,
    tokens: &mut Vec<Token>,
) -> Result<usize, DateFormatError> {
    let letter = chars[index];
    let length = chars[index..].iter().take_while(|&&c| c == letter).count();
    let two = length.min(2);
    tokens.push(match letter {
        'h' => Token::Hour12(two),
        'H' => Token::Hour24(two),
        'm' => Token::Minute(two),
        's' => Token::Second(two),
        'f' | 'F' if length > MAX_FRACTION => return Err(DateFormatError::FractionTooLong),
        'f' | 'F' => Token::Fraction {
            digits: length,
            trim: letter == 'F',
        },
        't' => Token::Designator {
            initial_only: length == 1,
        },
        'd' if length <= 2 => Token::Day(length),
        'd' => Token::DayName {
            abbreviated: length == 3,
        },
        'M' if length <= 2 => Token::Month(length),
        'M' => Token::MonthName {
            abbreviated: length == 3,
            genitive: beside_day_number(chars, index, length),
        },
        'y' => Token::Year(length),
        'g' => Token::Era,
        'z' => Token::Offset(length.min(3)),
        // The next ones are read one at a time.
        other => {
            tokens.push(single(other));
            return Ok(1);
        }
    });
    Ok(length)
}

fn single(c: char) -> Token {
    match c {
        'K' => Token::RoundTripOffset,
        ':' => Token::TimeSeparator,
        '/' => Token::DateSeparator,
        other => Token::Literal(other),
    }
}

/// `IsUseGenitiveForm` of .NET: a month name takes the genitive when the nearest `d`
/// before or after it belongs to a day number (`d` or `dd`) and not to a day name.
/// Like .NET, it also sees the `d` inside quoted text.
fn beside_day_number(chars: &[char], index: usize, length: usize) -> bool {
    let is_day = |c: &&char| **c == 'd';
    let before = chars[..index].iter().rev().skip_while(|c| **c != 'd');
    let after = chars[index + length..].iter().skip_while(|c| **c != 'd');
    let run_before = before.take_while(is_day).count();
    let run_after = after.take_while(is_day).count();
    (1..=2).contains(&run_before) || (1..=2).contains(&run_after)
}
