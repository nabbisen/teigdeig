//! Hostnames (decision record 0012).
//!
//! A hostname chooses the tenant whose content the public sees, so it has
//! exactly one spelling, and only that spelling is stored, compared and used
//! in a key.

use core::fmt;

use crate::macros::text_value;

#[cfg(test)]
mod tests;

/// A hostname in its canonical spelling: lower-case ASCII labels of letters,
/// digits and hyphens, separated by dots.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hostname(String);

/// Why a text is not a hostname that can be bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostnameError {
    /// The text is empty.
    Empty,
    /// The text has characters outside ASCII. An internationalised name has
    /// to be given in its ASCII form (`xn--…`).
    NotAscii,
    /// The text has a port, as in `example.org:8080`.
    Port,
    /// The text is longer than 253 characters.
    TooLong,
    /// A label is empty, as in `example..org`.
    EmptyLabel,
    /// A label is longer than 63 characters.
    LabelTooLong,
    /// A character is not a letter, a digit, a hyphen or a dot. This is
    /// also what a wildcard and an IPv6 address are refused with.
    Character,
    /// A label starts or ends with a hyphen.
    Hyphen,
    /// There is only one label, as in `localhost`.
    SingleLabel,
    /// The last label consists of digits, as in an IPv4 address.
    NumericLastLabel,
}

impl fmt::Display for HostnameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the hostname is empty",
            Self::NotAscii => {
                "the hostname has characters outside ASCII; give an internationalised name in its ASCII form, which starts with xn--"
            }
            Self::Port => "the hostname must not have a port",
            Self::TooLong => "the hostname has more than 253 characters",
            Self::EmptyLabel => "the hostname has an empty part between two dots",
            Self::LabelTooLong => "a part of the hostname has more than 63 characters",
            Self::Character => {
                "the hostname may contain only letters, digits, hyphens and dots"
            }
            Self::Hyphen => "a part of the hostname starts or ends with a hyphen",
            Self::SingleLabel => "the hostname needs at least two parts, as in www.example.org",
            Self::NumericLastLabel => {
                "the last part of the hostname must not be a number; addresses cannot be bound"
            }
        })
    }
}

impl std::error::Error for HostnameError {}

impl Hostname {
    /// The largest number of characters of a hostname.
    pub const MAX_LENGTH: usize = 253;
    /// The largest number of characters of one label.
    pub const MAX_LABEL_LENGTH: usize = 63;

    /// Brings a hostname to its canonical spelling, or refuses it.
    ///
    /// Upper case is lowered and one trailing dot is removed. Nothing else is
    /// repaired.
    pub fn parse(input: &str) -> Result<Self, HostnameError> {
        if input.is_empty() {
            return Err(HostnameError::Empty);
        }
        if !input.is_ascii() {
            return Err(HostnameError::NotAscii);
        }
        let name = input
            .strip_suffix('.')
            .unwrap_or(input)
            .to_ascii_lowercase();
        if name.is_empty() {
            return Err(HostnameError::Empty);
        }
        if let Some((host, port)) = name.split_once(':')
            && !host.contains(['[', ']'])
            && !port.is_empty()
            && port.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(HostnameError::Port);
        }
        if name.len() > Self::MAX_LENGTH {
            return Err(HostnameError::TooLong);
        }
        let mut labels = 0_usize;
        let mut last_is_numeric = false;
        for label in name.split('.') {
            labels += 1;
            if label.is_empty() {
                return Err(HostnameError::EmptyLabel);
            }
            if !label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return Err(HostnameError::Character);
            }
            if label.len() > Self::MAX_LABEL_LENGTH {
                return Err(HostnameError::LabelTooLong);
            }
            if label.starts_with('-') || label.ends_with('-') {
                return Err(HostnameError::Hyphen);
            }
            last_is_numeric = label.bytes().all(|byte| byte.is_ascii_digit());
        }
        if last_is_numeric {
            return Err(HostnameError::NumericLastLabel);
        }
        if labels < 2 {
            return Err(HostnameError::SingleLabel);
        }
        Ok(Self(name))
    }

    /// The hostname as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this hostname is `suffix` itself or a name under it.
    /// `www.example.org` is under `example.org`; `badexample.org` is not.
    #[must_use]
    pub fn is_under(&self, suffix: &Hostname) -> bool {
        match self.0.strip_suffix(suffix.as_str()) {
            Some("") => true,
            Some(rest) => rest.ends_with('.'),
            None => false,
        }
    }
}

impl fmt::Display for Hostname {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

text_value!(Hostname, HostnameError);
