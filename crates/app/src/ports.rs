//! The ports: what the use cases need from the platform.
//!
//! Each port has one adapter in production and one in the tests. The
//! contracts below are what both must keep, and both are asked to: the
//! crate `teigdeig-port-contracts` holds each promise as a check, which the
//! tests run on their stand-ins and the probe Worker runs on the adapters
//! in the local runtime. The comments say what was observed of the platform
//! and where that is recorded.

use std::collections::BTreeMap;

use teigdeig_core::digest::Sha256;
use teigdeig_core::time::Timestamp;

use crate::error::AppError;
use crate::statements::{Scope, Sql};

/// The largest integer that a database and a JavaScript runtime exchange
/// without loss: 53 bits. An adapter refuses a larger one, and one below
/// the same distance from zero, on its way in and on its way out. It never
/// rounds one.
pub const MAX_INTEGER: i64 = (1 << 53) - 1;

/// The largest object that [`Bucket::get`] reads. What the use cases read
/// are bindings, pointers and manifests, which are far smaller; an adapter
/// refuses a larger object and reads no part of it.
pub const MAX_READ_BYTES: u64 = 1024 * 1024;

/// A value that is bound to a statement or read from a row.
///
/// SQLite has more types than these. The schema uses integers and text only,
/// which a database and a JavaScript runtime exchange without loss: an
/// integer here is always within 53 bits ([`MAX_INTEGER`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlValue {
    Null,
    Integer(i64),
    Text(String),
}

impl From<&str> for SqlValue {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for SqlValue {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i64> for SqlValue {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}

impl From<u32> for SqlValue {
    fn from(number: u32) -> Self {
        Self::Integer(i64::from(number))
    }
}

impl From<usize> for SqlValue {
    /// A count or a limit. One that does not fit is the largest there is.
    fn from(number: usize) -> Self {
        Self::Integer(i64::try_from(number).unwrap_or(i64::MAX))
    }
}

impl From<Timestamp> for SqlValue {
    fn from(time: Timestamp) -> Self {
        Self::Integer(time.as_millis())
    }
}

impl<T: Into<SqlValue>> From<Option<T>> for SqlValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

/// A statement of the catalogue with the values for its parameters, in the
/// order `?1`, `?2`, ….
///
/// Only this crate makes one. An adapter reads it and runs it. Code outside
/// this crate cannot put a statement together, and so cannot run SQL that
/// is not in the catalogue, or bind a tenant of its own choice:
///
/// ```compile_fail
/// use teigdeig_app::ports::Statement;
/// use teigdeig_app::statements::ENTRIES;
///
/// let forged = Statement { sql: &ENTRIES, values: Vec::new() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    sql: &'static Sql,
    values: Vec<SqlValue>,
}

impl Statement {
    pub(crate) const fn new(sql: &'static Sql, values: Vec<SqlValue>) -> Self {
        Self { sql, values }
    }

    /// The statement of the catalogue.
    #[must_use]
    pub const fn sql(&self) -> &'static Sql {
        self.sql
    }

    /// The values of the parameters, in the order `?1`, `?2`, ….
    #[must_use]
    pub fn values(&self) -> &[SqlValue] {
        &self.values
    }
}

/// One row of a result: its values by the names of their columns.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row(pub BTreeMap<String, SqlValue>);

impl Row {
    fn corrupt(&self, column: &str, expected: &str) -> AppError {
        AppError::Corrupt(format!(
            "the column {column} of a stored row is not {expected}"
        ))
    }

    /// The text of a column that is never null.
    pub fn text(&self, column: &str) -> Result<&str, AppError> {
        match self.0.get(column) {
            Some(SqlValue::Text(text)) => Ok(text),
            _ => Err(self.corrupt(column, "text")),
        }
    }

    /// The text of a column that may be null.
    pub fn optional_text(&self, column: &str) -> Result<Option<&str>, AppError> {
        match self.0.get(column) {
            Some(SqlValue::Text(text)) => Ok(Some(text)),
            Some(SqlValue::Null) => Ok(None),
            _ => Err(self.corrupt(column, "text or null")),
        }
    }

    /// The integer of a column that is never null.
    pub fn integer(&self, column: &str) -> Result<i64, AppError> {
        match self.0.get(column) {
            Some(SqlValue::Integer(number)) => Ok(*number),
            _ => Err(self.corrupt(column, "an integer")),
        }
    }

    /// The integer of a column that may be null.
    pub fn optional_integer(&self, column: &str) -> Result<Option<i64>, AppError> {
        match self.0.get(column) {
            Some(SqlValue::Integer(number)) => Ok(Some(*number)),
            Some(SqlValue::Null) => Ok(None),
            _ => Err(self.corrupt(column, "an integer or null")),
        }
    }
}

/// What one statement did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    /// The rows that the statement returned.
    pub rows: Vec<Row>,
    /// The number of rows that the statement inserted, updated or deleted.
    pub changes: u64,
}

/// Why a database did not do what it was asked.
///
/// An adapter tells three things apart, because a caller does three
/// different things about them. Where it cannot tell, it says
/// [`SqlError::Unavailable`]: trying again is safe, and giving up early is
/// not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlError {
    /// A constraint of the schema refused the statement. Nothing changed.
    Constraint(String),
    /// The database refused the statement itself, or answered with
    /// something that cannot be used: a table that is missing, a value of a
    /// kind that the schema does not have, an answer without the number of
    /// rows that changed. Trying again will not help.
    Broken(String),
    /// The database could not be reached or failed. Nothing is known about
    /// whether the statement took effect, except for a batch, which takes
    /// effect completely or not at all.
    Unavailable(String),
}

/// A SQLite database.
pub trait SqlExecutor {
    /// Runs one statement.
    fn run(&self, statement: Statement) -> impl Future<Output = Result<Outcome, SqlError>>;

    /// Runs the statements in order in one transaction: either all of them
    /// take effect or none does. Returns one outcome for each statement.
    fn batch(
        &self,
        statements: Vec<Statement>,
    ) -> impl Future<Output = Result<Vec<Outcome>, SqlError>>;
}

/// What the bucket knows about an object without reading it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectInfo {
    /// The version of the object, to be given back to [`Bucket::replace`].
    pub etag: String,
    /// The size of the object in bytes.
    pub bytes: u64,
    /// The SHA-256 digest that the bucket verified when the object was
    /// written, if it was written with one.
    pub sha256: Option<Sha256>,
}

/// An object with its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub info: ObjectInfo,
    pub body: Vec<u8>,
}

/// An object to write. The bucket verifies the digest against the bytes
/// that it received, and stores nothing when they do not agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewObject<'a> {
    pub body: &'a [u8],
    pub sha256: Sha256,
    pub content_type: &'static str,
}

impl<'a> NewObject<'a> {
    /// An object of JSON with the digest of its bytes.
    #[must_use]
    pub fn json(body: &'a [u8]) -> Self {
        Self {
            body,
            sha256: Sha256::of(body),
            content_type: "application/json",
        }
    }
}

/// What [`Bucket::create`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Created {
    /// The object was written.
    Stored,
    /// There was already an object under the key. It was not touched.
    AlreadyExists,
}

/// What [`Bucket::replace`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replaced {
    /// The object was replaced.
    Stored,
    /// The object under the key is not the version that was expected, or
    /// there is none. Nothing was written.
    Conflict,
}

/// The bucket could not be reached, failed, or refused an object whose
/// digest did not match its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BucketError(pub String);

/// The bucket of published releases.
///
/// The bucket is strongly consistent: an object that was written is seen by
/// every later read. The two conditional writes are what the integrity of
/// publication rests on; how R2 behaves for them was observed in the local
/// runtime and is recorded in the validation page of the documentation.
pub trait Bucket {
    /// Reads what the bucket knows about an object.
    fn head(&self, key: &str) -> impl Future<Output = Result<Option<ObjectInfo>, BucketError>>;

    /// Reads an object completely. Only for the small objects of a release:
    /// an object of more than [`MAX_READ_BYTES`] is an error.
    fn get(&self, key: &str) -> impl Future<Output = Result<Option<StoredObject>, BucketError>>;

    /// Writes an object only if there is none under the key.
    fn create(
        &self,
        key: &str,
        object: NewObject<'_>,
    ) -> impl Future<Output = Result<Created, BucketError>>;

    /// Replaces an object only if it is still the version `expected_etag`.
    fn replace(
        &self,
        key: &str,
        expected_etag: &str,
        object: NewObject<'_>,
    ) -> impl Future<Output = Result<Replaced, BucketError>>;
}

/// Where the data of a tenant lives (decision record 0008). The registry
/// records it for each tenant; 0.1.0 has one placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// One database that all tenants share.
    Shared,
}

impl Placement {
    /// The name of the placement, as the registry stores it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shared => "shared",
        }
    }

    /// Reads the name of a placement.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        (name == "shared").then_some(Self::Shared)
    }
}

/// Shows that a call comes from a use case of this crate.
///
/// The stores of a [`Ports`] are handed out against this value, and only
/// this crate can make it. Code that holds the ports — the interface, a
/// Worker — passes them to a use case and cannot reach into a store itself:
///
/// ```compile_fail
/// use teigdeig_app::ports::{Ports, UseCaseKey};
///
/// fn reach<P: Ports>(ports: &P) {
///     let _bucket = ports.published(UseCaseKey(()));
/// }
/// ```
///
/// An adapter is given the key with every call, and has no use for it: it
/// holds the stores already.
#[derive(Debug)]
pub struct UseCaseKey(());

/// The key of the use cases. A constant, so every use makes a new value.
pub(crate) const KEY: UseCaseKey = UseCaseKey(());

/// Everything that a use case needs from the platform.
pub trait Ports {
    type Sql: SqlExecutor;
    type Bucket: Bucket;

    /// The registry: tenants, sites, hostnames, principals, memberships.
    fn registry(&self, key: UseCaseKey) -> &Self::Sql;

    /// The database that holds the data of tenants with this placement.
    /// Inside this crate, only [`crate::tenant_data`] calls this, for a
    /// [`crate::tenant_data::TenantSession`].
    fn tenant_database(&self, key: UseCaseKey, placement: Placement) -> &Self::Sql;

    /// The bucket of published releases.
    fn published(&self, key: UseCaseKey) -> &Self::Bucket;

    /// The current time.
    fn now(&self) -> Timestamp;

    /// 80 random bits, for a new identifier. They need not be secret, and
    /// must not repeat.
    fn random(&self) -> u128;
}

/// Makes a statement. The values are bound in the order of the parameters.
#[must_use]
pub(crate) fn statement<const N: usize>(sql: &'static Sql, values: [SqlValue; N]) -> Statement {
    Statement::new(sql, values.into())
}

/// The database that a statement of the given scope must run on. A
/// statement of the registry never reaches a tenant database, and the other
/// way round: the two never meet in one place (decision record 0009).
pub(crate) fn assert_scope(sql: &'static Sql, scope: Scope) -> Result<(), AppError> {
    if sql.scope() == scope {
        Ok(())
    } else {
        Err(AppError::Corrupt(format!(
            "the statement {} was sent to the wrong database",
            sql.name()
        )))
    }
}
