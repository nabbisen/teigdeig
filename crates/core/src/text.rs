//! Rules for text that people write.
//!
//! Stored text is plain. It has no control character, and the only line
//! break that it may have is a line feed, in a text that may have lines at
//! all. The rule is here once, for names and for the fields of content.
//!
//! Nothing is repaired: a text that breaks the rule is refused, and the
//! refusal names the character, which the person who wrote the text often
//! cannot see.

use core::fmt;

#[cfg(test)]
mod tests;

/// What a text has that it may not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextProblem {
    /// A line break in a text of one line.
    LineBreak,
    /// A carriage return in a text of several lines. Its lines end with a
    /// line feed alone.
    CarriageReturn,
    /// A control character, or a character that separates lines or
    /// paragraphs and is not a line feed.
    Character(char),
}

impl fmt::Display for TextProblem {
    /// The problem as the end of a sentence: "the name …", "the field …".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineBreak => f.write_str("must be one line, without a line break"),
            Self::CarriageReturn => {
                f.write_str("must end its lines with a line feed alone, without a carriage return")
            }
            Self::Character(character) => write!(
                f,
                "must not have the character U+{:04X}",
                u32::from(*character)
            ),
        }
    }
}

/// Whether a character ends a line for some program that shows text: the
/// line feed, the carriage return, the vertical tab, the form feed, the
/// "next line" of ISO 6429, and the separators of lines and of paragraphs.
#[must_use]
pub const fn breaks_line(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// Finds the first thing that a text may not have.
///
/// A text of one line (`lines` is `false`) has no line break of any kind and
/// no tab. A text of several lines may have line feeds and tabs, and no
/// other way of breaking a line.
#[must_use]
pub fn problem(text: &str, lines: bool) -> Option<TextProblem> {
    text.chars().find_map(|character| match character {
        '\n' | '\t' if lines => None,
        '\r' if lines => Some(TextProblem::CarriageReturn),
        other if breaks_line(other) && !lines => Some(TextProblem::LineBreak),
        other if breaks_line(other) || other.is_control() => Some(TextProblem::Character(other)),
        _ => None,
    })
}
