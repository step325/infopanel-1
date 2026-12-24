//! The line break classes of the characters, numbered as the pair table is.

use unicode_linebreak::{BreakClass, break_property};

/// The classes in the order of the pair table, then those it does not hold.
const OP: u8 = 0;
const ORDER: [BreakClass; 32] = {
    use BreakClass::*;
    [
        OpenPunctuation,
        ClosePunctuation,
        CloseParenthesis,
        Quotation,
        NonBreakingGlue,
        NonStarter,
        Exclamation,
        Symbol,
        InfixSeparator,
        Prefix,
        Postfix,
        Numeric,
        Alphabetic,
        HebrewLetter,
        Ideographic,
        Inseparable,
        Hyphen,
        After,
        Before,
        BeforeAndAfter,
        ZeroWidthSpace,
        CombiningMark,
        WordJoiner,
        HangulLvSyllable,
        HangulLvtSyllable,
        HangulLJamo,
        HangulVJamo,
        HangulTJamo,
        RegionalIndicator,
        EmojiBase,
        EmojiModifier,
        ZeroWidthJoiner,
    ]
};
const CB: u8 = 32;
pub(super) const AL: u8 = 12;
pub(super) const NS: u8 = 5;
pub(super) const HL: u8 = 13;
pub(super) const HY: u8 = 16;
pub(super) const BA: u8 = 17;
pub(super) const WJ: u8 = 22;
pub(super) const RI: u8 = 28;
pub(super) const ZWJ: u8 = 31;
pub(super) const BK: u8 = 33;
pub(super) const CR: u8 = 34;
pub(super) const LF: u8 = 35;
pub(super) const NL: u8 = 36;
pub(super) const SP: u8 = 37;

/// The class of a character, the ambiguous ones resolved as `mapClass` does.
pub(super) fn class(character: u32) -> u8 {
    match break_property(character) {
        BreakClass::Mandatory => BK,
        BreakClass::CarriageReturn => CR,
        BreakClass::LineFeed => LF,
        BreakClass::NextLine => NL,
        BreakClass::Space => SP,
        BreakClass::Contingent => CB,
        BreakClass::ConditionalJapaneseStarter => NS,
        other => {
            let found = ORDER.iter().position(|&class| class == other);
            found.map_or(AL, |at| OP + at as u8)
        }
    }
}

/// Whether the character is a space, after which a forced break skips.
pub(super) fn is_space(character: u32) -> bool {
    class(character) == SP
}
