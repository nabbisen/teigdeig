//! SHA-256 digests.
//!
//! A published document is addressed by the digest of its bytes, and a
//! pointer names a manifest by its digest. A digest is written as 64
//! hexadecimal digits in lower case.

use core::fmt::{self, Write as _};

use sha2::Digest as _;

use crate::macros::text_value;

#[cfg(test)]
mod tests;

/// The SHA-256 digest of some bytes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256([u8; 32]);

/// Why a text is not a digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestError {
    /// The text does not have 64 characters.
    Length,
    /// A character is not a hexadecimal digit in lower case.
    Character,
}

impl fmt::Display for DigestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Length => "a digest has 64 characters",
            Self::Character => "a digest has only the characters 0 to 9 and a to f",
        })
    }
}

impl std::error::Error for DigestError {}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

impl Sha256 {
    /// Computes the digest of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(sha2::Sha256::digest(bytes).into())
    }

    /// Wraps 32 bytes that are already a digest.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The 32 bytes of the digest.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Reads 64 hexadecimal digits in lower case.
    pub fn parse(text: &str) -> Result<Self, DigestError> {
        if text.len() != 64 {
            return Err(DigestError::Length);
        }
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        for (target, [high, low]) in bytes.iter_mut().zip(pairs) {
            let high = hex_value(*high).ok_or(DigestError::Character)?;
            let low = hex_value(*low).ok_or(DigestError::Character)?;
            *target = (high << 4) | low;
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sha256:")?;
        fmt::Display::fmt(self, f)?;
        f.write_char(' ')
    }
}

text_value!(Sha256, DigestError);
