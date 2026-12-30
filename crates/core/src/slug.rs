//! Slugs: names for people.
//!
//! A slug is a short name in lower case that is safe in a path: letters,
//! digits, and single hyphens between them. It is unique where it has to be
//! and it may change. Storage and references use identifiers instead
//! (decision record 0011).

use core::fmt;

use crate::macros::text_value;

#[cfg(test)]
mod tests;

/// A name of 1 to 63 characters: `a`–`z`, `0`–`9`, and single hyphens that
/// are neither first nor last.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

/// Why a text is not a slug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlugError {
    /// The text is empty.
    Empty,
    /// The text has more than 63 characters.
    TooLong,
    /// A character is not a lower-case letter, a digit or a hyphen.
    Character,
    /// A hyphen is first, last, or follows another hyphen.
    Hyphen,
}

impl fmt::Display for SlugError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the name is empty",
            Self::TooLong => "the name has more than 63 characters",
            Self::Character => "the name may contain only a to z, 0 to 9 and hyphens",
            Self::Hyphen => "a hyphen may only stand between two letters or digits",
        })
    }
}

impl std::error::Error for SlugError {}

impl Slug {
    /// The largest number of characters of a slug.
    pub const MAX_LENGTH: usize = 63;

    /// Reads a slug. Nothing is repaired: upper case and spaces are refused.
    pub fn parse(text: &str) -> Result<Self, SlugError> {
        if text.is_empty() {
            return Err(SlugError::Empty);
        }
        if text.len() > Self::MAX_LENGTH {
            return Err(SlugError::TooLong);
        }
        let mut previous_was_hyphen = true;
        for byte in text.bytes() {
            match byte {
                b'a'..=b'z' | b'0'..=b'9' => previous_was_hyphen = false,
                b'-' if previous_was_hyphen => return Err(SlugError::Hyphen),
                b'-' => previous_was_hyphen = true,
                _ => return Err(SlugError::Character),
            }
        }
        if previous_was_hyphen {
            return Err(SlugError::Hyphen);
        }
        Ok(Self(text.to_owned()))
    }

    /// The slug as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

text_value!(Slug, SlugError);
