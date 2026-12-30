//! What a use case can fail with.
//!
//! The kinds are few on purpose, and each has one meaning for a caller:
//! *refused* (you may not), *invalid* (the input is wrong, and here is how),
//! *conflict* (the input is fine, the state is not), *unavailable* (try
//! again) and *corrupt* (trying again will not help, and somebody has to
//! look).

use core::fmt;
use std::collections::BTreeMap;

use teigdeig_core::authz::Refusal;
use teigdeig_core::id::{PublicationId, TenantId};

use crate::ports::{BucketError, SqlError};

/// Why the state of the system does not allow a request that is valid in
/// itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conflict {
    /// A tenant already has this slug. It is named: only the operator
    /// creates tenants, and an operator whose answer was lost can find out
    /// that the tenant is the one that it asked for.
    TenantSlugTaken { tenant: TenantId },
    /// Another entry of the same schema already has this slug.
    EntrySlugTaken,
    /// The hostname is already bound to another site.
    HostnameTaken,
    /// The entry has a newer revision than the one that the change was
    /// based on.
    RevisionMoved { head: u32 },
    /// Another publication of the site is not finished yet. It is named, so
    /// that the caller can look at it, continue it or give it up.
    PublicationInProgress { publication: PublicationId },
    /// The publication has begun to activate its release. It cannot be
    /// given up any more, only finished by repeating its request.
    ActivationStarted,
    /// The publication is published. What is published is not given up; it
    /// is replaced by the next publication, or by serving an earlier
    /// release again.
    AlreadyPublished,
    /// The idempotency key was already used for a different request.
    IdempotencyKeyReused,
    /// The change would leave the tenant without an owner.
    LastOwner,
}

impl Conflict {
    /// The name of the conflict in an answer.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::TenantSlugTaken { .. } => "tenant-slug-taken",
            Self::EntrySlugTaken => "entry-slug-taken",
            Self::HostnameTaken => "hostname-taken",
            Self::RevisionMoved { .. } => "revision-moved",
            Self::PublicationInProgress { .. } => "publication-in-progress",
            Self::ActivationStarted => "activation-started",
            Self::AlreadyPublished => "publication-published",
            Self::IdempotencyKeyReused => "idempotency-key-reused",
            Self::LastOwner => "last-owner",
        }
    }
}

impl fmt::Display for Conflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TenantSlugTaken { tenant } => {
                write!(f, "the tenant {tenant} already has this slug")
            }
            Self::EntrySlugTaken => {
                f.write_str("another entry of the same schema already has this slug")
            }
            Self::HostnameTaken => f.write_str("the hostname is already bound to another site"),
            Self::RevisionMoved { head } => write!(
                f,
                "the entry was changed in the meantime; its newest revision is {head}"
            ),
            Self::PublicationInProgress { publication } => write!(
                f,
                "the publication {publication} of this site is not finished yet"
            ),
            Self::ActivationStarted => f.write_str(
                "the publication has begun to activate its release; \
                 repeat its request to finish it",
            ),
            Self::AlreadyPublished => f.write_str(
                "the publication is published; publish again, or serve an earlier release \
                 again, to replace it",
            ),
            Self::IdempotencyKeyReused => {
                f.write_str("the idempotency key was already used for a different request")
            }
            Self::LastOwner => f.write_str("a tenant must keep at least one owner"),
        }
    }
}

/// The problems of an input, by the name of the field.
pub type Problems = BTreeMap<String, String>;

/// Why a use case did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// The caller may not do this, or the thing does not exist for them.
    Refused(Refusal),
    /// The input is wrong.
    Invalid(Problems),
    /// The input is fine and the state of the system does not allow it.
    Conflict(Conflict),
    /// A store could not be reached or failed. Repeating the request is
    /// safe and may succeed.
    Unavailable(String),
    /// Stored data is not what this code wrote, or a store cannot do what
    /// this code asks of it. Repeating the request will not help.
    Corrupt(String),
}

impl AppError {
    /// An input with one problem.
    #[must_use]
    pub fn invalid(field: &str, problem: impl fmt::Display) -> Self {
        Self::Invalid(Problems::from([(field.to_owned(), problem.to_string())]))
    }

    /// The thing does not exist, or not for this caller.
    #[must_use]
    pub const fn not_found() -> Self {
        Self::Refused(Refusal::NotFound)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "refused: {refusal}"),
            Self::Invalid(problems) => {
                f.write_str("invalid input:")?;
                for (field, problem) in problems {
                    write!(f, " {field}: {problem};")?;
                }
                Ok(())
            }
            Self::Conflict(conflict) => write!(f, "conflict: {conflict}"),
            Self::Unavailable(reason) => write!(f, "temporarily unavailable: {reason}"),
            Self::Corrupt(reason) => write!(f, "stored data cannot be used: {reason}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<Refusal> for AppError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<Conflict> for AppError {
    fn from(conflict: Conflict) -> Self {
        Self::Conflict(conflict)
    }
}

/// A constraint that refuses a statement is a defect: every rule that a
/// caller can run into is checked by a guarded statement first, and the
/// constraints of the schema are the second line. So is a statement that
/// the database cannot run at all. A database that cannot be reached is not
/// a defect.
impl From<SqlError> for AppError {
    fn from(error: SqlError) -> Self {
        match error {
            SqlError::Constraint(reason) => Self::Corrupt(format!(
                "a constraint of the schema refused a statement: {reason}"
            )),
            SqlError::Broken(reason) => Self::Corrupt(format!(
                "the database cannot run a statement, or its answer cannot be used: {reason}"
            )),
            SqlError::Unavailable(reason) => Self::Unavailable(format!("database: {reason}")),
        }
    }
}

impl From<BucketError> for AppError {
    fn from(BucketError(reason): BucketError) -> Self {
        Self::Unavailable(format!("bucket: {reason}"))
    }
}
