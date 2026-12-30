//! The states of a publication (decision record 0006).
//!
//! A publication is one attempt to change what a site serves. It moves
//! through its states in one direction, each step is stored before the next
//! begins, and every step can be repeated, so an interrupted publication is
//! continued and never restarted.
//!
//! ```text
//! publish:     requested → validating → building → uploading → verifying → activating → published
//! reactivate:  requested ─────────────────────────────────────→ verifying → activating → published
//! any state before activating → failed
//! ```
//!
//! From `activating` on there is one way only, forward: the pointer of the
//! site may already name the release, so a publication that is being
//! activated can be finished and can neither fail nor be given up.

use core::fmt;

use crate::macros::text_value;

#[cfg(test)]
mod tests;

/// What a publication does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicationKind {
    /// Builds a new release from the content that is marked ready, and
    /// serves it.
    Publish,
    /// Serves an earlier release of the same site again.
    Reactivate,
}

impl PublicationKind {
    /// The name of the kind, as it is stored and shown.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Publish => "publish",
            Self::Reactivate => "reactivate",
        }
    }

    /// Reads the name of a kind.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Publish, Self::Reactivate]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

/// Where a publication is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PublicationState {
    /// Accepted. The content to publish is frozen.
    Requested,
    /// The frozen content is being checked against its schemas.
    Validating,
    /// The documents and the manifest are being made.
    Building,
    /// The documents and the manifest are being written to the bucket.
    Uploading,
    /// Every object of the manifest is being confirmed in the bucket.
    Verifying,
    /// The pointer of the site is being replaced.
    Activating,
    /// The site serves the release. Final.
    Published,
    /// The publication stopped, and the site serves what it served before.
    /// Final.
    Failed,
}

impl PublicationState {
    /// Every state, in the order in which a publication passes them.
    pub const ALL: [Self; 8] = [
        Self::Requested,
        Self::Validating,
        Self::Building,
        Self::Uploading,
        Self::Verifying,
        Self::Activating,
        Self::Published,
        Self::Failed,
    ];

    /// The name of the state, as it is stored and shown.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Validating => "validating",
            Self::Building => "building",
            Self::Uploading => "uploading",
            Self::Verifying => "verifying",
            Self::Activating => "activating",
            Self::Published => "published",
            Self::Failed => "failed",
        }
    }

    /// Reads the name of a state.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.name() == name)
    }

    /// Whether the publication is over.
    #[must_use]
    pub const fn is_final(self) -> bool {
        matches!(self, Self::Published | Self::Failed)
    }

    /// Whether a publication in this state can still end as failed: every
    /// state before `activating`.
    #[must_use]
    pub const fn can_fail(self) -> bool {
        matches!(
            self,
            Self::Requested | Self::Validating | Self::Building | Self::Uploading | Self::Verifying
        )
    }

    /// The state that follows this one when the step succeeds, or `None`
    /// when the publication is over.
    #[must_use]
    pub const fn next(self, kind: PublicationKind) -> Option<Self> {
        match (self, kind) {
            (Self::Requested, PublicationKind::Publish) => Some(Self::Validating),
            (Self::Requested, PublicationKind::Reactivate) => Some(Self::Verifying),
            (Self::Validating, _) => Some(Self::Building),
            (Self::Building, _) => Some(Self::Uploading),
            (Self::Uploading, _) => Some(Self::Verifying),
            (Self::Verifying, _) => Some(Self::Activating),
            (Self::Activating, _) => Some(Self::Published),
            (Self::Published | Self::Failed, _) => None,
        }
    }
}

impl fmt::Display for PublicationState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Why a publication failed. A failure is a fact about the content or about
/// the stored release, and repeating the request would fail again; a store
/// that is briefly unavailable is not a failure, and leaves the publication
/// where it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCode {
    /// A frozen revision is not valid for its schema.
    InvalidContent,
    /// The release would have more documents than a release may have.
    TooManyDocuments,
    /// The documents of the release would be larger, together, than a
    /// release may be.
    ReleaseTooLarge,
    /// The release to serve again does not belong to the site.
    ReleaseNotFound,
    /// An object in the bucket is missing or is not what the release says.
    IntegrityMismatch,
    /// Building the same inputs twice gave different bytes.
    NotDeterministic,
    /// A member gave the publication up before it was activated.
    Abandoned,
}

impl FailureCode {
    /// Every failure code.
    pub const ALL: [Self; 7] = [
        Self::InvalidContent,
        Self::TooManyDocuments,
        Self::ReleaseTooLarge,
        Self::ReleaseNotFound,
        Self::IntegrityMismatch,
        Self::NotDeterministic,
        Self::Abandoned,
    ];

    /// The name of the code, as it is stored and shown.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::InvalidContent => "invalid-content",
            Self::TooManyDocuments => "too-many-documents",
            Self::ReleaseTooLarge => "release-too-large",
            Self::ReleaseNotFound => "release-not-found",
            Self::IntegrityMismatch => "integrity-mismatch",
            Self::NotDeterministic => "not-deterministic",
            Self::Abandoned => "abandoned",
        }
    }

    /// Reads the name of a code.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|code| code.name() == name)
    }

    /// Who can do something about the failure.
    #[must_use]
    pub const fn cause(self) -> FailureCause {
        match self {
            Self::InvalidContent | Self::TooManyDocuments | Self::ReleaseTooLarge => {
                FailureCause::Content
            }
            Self::Abandoned => FailureCause::GivenUp,
            Self::ReleaseNotFound | Self::IntegrityMismatch | Self::NotDeterministic => {
                FailureCause::Platform
            }
        }
    }
}

/// Who can do something about a publication that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCause {
    /// The content: its authors change it and publish again.
    Content,
    /// A member gave the publication up.
    GivenUp,
    /// What is stored, or the software: the operator has to look.
    Platform,
}

/// The key that makes a request to publish repeatable: the same key for the
/// same site always means the same publication.
///
/// 1 to 64 characters: letters, digits, `-` and `_`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdempotencyKey(String);

/// Why a text is not an idempotency key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdempotencyKeyError;

impl fmt::Display for IdempotencyKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an idempotency key has 1 to 64 letters, digits, hyphens or underscores")
    }
}

impl std::error::Error for IdempotencyKeyError {}

impl IdempotencyKey {
    /// Reads a key.
    pub fn parse(text: &str) -> Result<Self, IdempotencyKeyError> {
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_');
        if text.is_empty() || text.len() > 64 || !text.bytes().all(allowed) {
            return Err(IdempotencyKeyError);
        }
        Ok(Self(text.to_owned()))
    }

    /// The key as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdempotencyKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

text_value!(IdempotencyKey, IdempotencyKeyError);
