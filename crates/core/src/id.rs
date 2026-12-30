//! Identifiers (decision record 0011).
//!
//! An identifier is 128 bits — 48 bits of time and 80 bits of randomness —
//! written as a prefix that says its kind, an underscore, and 26 characters of
//! Crockford's base 32 in lower case: `ten_01jz3k8m5qx7r2v9w4c6n0p1ad`.
//!
//! There is one spelling for each identifier, each kind is its own type, and
//! an identifier is never a secret: knowing one grants nothing.

use core::fmt::{self, Write as _};

use crate::macros::text_value;
use crate::time::Timestamp;

#[cfg(test)]
mod tests;

const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
const ENCODED_LENGTH: usize = 26;
const RANDOM_BITS: u32 = 80;
const RANDOM_MASK: u128 = (1 << RANDOM_BITS) - 1;
const TIME_MASK: u128 = (1 << 48) - 1;

/// Why a text is not an identifier of the expected kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError {
    /// The text does not start with the prefix of the expected kind.
    Prefix,
    /// The part after the prefix does not have 26 characters.
    Length,
    /// A character is not in the alphabet. Upper case is not.
    Character,
    /// The value does not fit 128 bits.
    Range,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Prefix => "the identifier does not have the prefix of the expected kind",
            Self::Length => "the identifier does not have 26 characters after its prefix",
            Self::Character => "the identifier has a character outside its alphabet",
            Self::Range => "the identifier is too large",
        })
    }
}

impl std::error::Error for IdError {}

fn compose(time: Timestamp, random: u128) -> u128 {
    let millis = u128::try_from(time.as_millis()).unwrap_or(0) & TIME_MASK;
    (millis << RANDOM_BITS) | (random & RANDOM_MASK)
}

fn write_value(value: u128, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for position in (0..ENCODED_LENGTH).rev() {
        let digit = usize::try_from((value >> (position * 5)) & 31).unwrap_or(0);
        let symbol = ALPHABET.get(digit).copied().unwrap_or(b'0');
        f.write_char(char::from(symbol))?;
    }
    Ok(())
}

fn read_value(text: &str) -> Result<u128, IdError> {
    if text.len() != ENCODED_LENGTH {
        return Err(IdError::Length);
    }
    let mut value: u128 = 0;
    for (index, byte) in text.bytes().enumerate() {
        let digit = ALPHABET
            .iter()
            .position(|&symbol| symbol == byte)
            .ok_or(IdError::Character)?;
        if index == 0 && digit > 7 {
            return Err(IdError::Range);
        }
        value = (value << 5) | u128::try_from(digit).unwrap_or(0);
    }
    Ok(value)
}

macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident, $prefix:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u128);

        impl $name {
            /// The prefix that says the kind, without the underscore.
            pub const PREFIX: &'static str = $prefix;

            /// Makes an identifier from the time of creation and 80 random
            /// bits. Bits of `random` above the 80th are ignored.
            #[must_use]
            pub fn from_parts(time: Timestamp, random: u128) -> Self {
                Self(compose(time, random))
            }

            /// Reads the canonical spelling and nothing else.
            pub fn parse(text: &str) -> Result<Self, IdError> {
                let rest = text
                    .strip_prefix(Self::PREFIX)
                    .and_then(|rest| rest.strip_prefix('_'))
                    .ok_or(IdError::Prefix)?;
                read_value(rest).map(Self)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(Self::PREFIX)?;
                f.write_char('_')?;
                write_value(self.0, f)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(self, f)
            }
        }

        text_value!($name, IdError);
    };
}

identifier!(
    /// Identifies a tenant: a boundary of ownership and security.
    TenantId,
    "ten"
);
identifier!(
    /// Identifies a site: one publication of a tenant, with its own
    /// hostnames and releases.
    SiteId,
    "sit"
);
identifier!(
    /// Identifies a principal: a person or a machine that can act.
    PrincipalId,
    "prn"
);
identifier!(
    /// Identifies an entry: one piece of a tenant's content.
    EntryId,
    "ent"
);
identifier!(
    /// Identifies a publication: one attempt to change what a site serves.
    PublicationId,
    "pub"
);
identifier!(
    /// Identifies a release: an immutable set of published documents.
    ReleaseId,
    "rel"
);
