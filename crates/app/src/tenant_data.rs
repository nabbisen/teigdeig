//! Reading and writing the data of one tenant (decision record 0008).
//!
//! The only way to a tenant's data is a `TenantData`, and the only way to
//! get one is to hold a [`TenantSession`], which exists only where the
//! registry was asked whether a principal is a member of that tenant. The
//! handle binds the tenant's identifier to every statement itself: a caller
//! passes the remaining values and cannot pass another tenant.

use teigdeig_core::authz::{Permission, Refusal, TenantAccess};
use teigdeig_core::digest::Sha256;
use teigdeig_core::id::{EntryId, PrincipalId, PublicationId, ReleaseId, SiteId, TenantId};
use teigdeig_core::publication::{FailureCode, IdempotencyKey, PublicationKind, PublicationState};
use teigdeig_core::slug::Slug;
use teigdeig_core::time::Timestamp;

use crate::error::AppError;
use crate::list::Listed;
use crate::ports::{
    KEY, Outcome, Placement, Ports, Row, SqlExecutor, SqlValue, Statement, assert_scope,
};
use crate::registry::{count, parsed, time};
use crate::statements::{self as sql, Scope, Sql};

/// A principal who is a member of a tenant, with what the member may do and
/// where the data of the tenant lives.
///
/// Made by [`crate::control::open_session`] and nowhere else: there is a
/// session only where the registry was asked. Every use case of a tenant
/// takes one, and nothing else opens the data of a tenant.
///
/// ```compile_fail
/// use teigdeig_app::ports::Placement;
/// use teigdeig_app::tenant_data::TenantSession;
/// use teigdeig_core::authz::TenantAccess;
///
/// fn forge(access: TenantAccess) -> TenantSession {
///     TenantSession::new(access, Placement::Shared)
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantSession {
    access: TenantAccess,
    placement: Placement,
}

impl TenantSession {
    pub(crate) const fn new(access: TenantAccess, placement: Placement) -> Self {
        Self { access, placement }
    }

    /// What the member may do in the tenant.
    #[must_use]
    pub const fn access(&self) -> &TenantAccess {
        &self.access
    }

    /// The tenant of the session.
    #[must_use]
    pub const fn tenant(&self) -> TenantId {
        self.access.tenant()
    }

    /// The principal of the session.
    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.access.principal()
    }

    /// Refuses unless the session has the permission.
    pub fn require(&self, permission: Permission) -> Result<(), Refusal> {
        self.access.require(permission)
    }
}

/// An entry, without the fields of its revisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryRecord {
    pub id: EntryId,
    pub schema: Slug,
    pub slug: Slug,
    /// The number of the newest revision.
    pub head_revision: u32,
    /// The revision that the next release contains, if any.
    pub ready_revision: Option<u32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One revision of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionRecord {
    pub number: u32,
    pub schema_version: u32,
    /// The fields as JSON, as they were validated and stored.
    pub fields: String,
    pub author: PrincipalId,
    pub created_at: Timestamp,
}

/// A publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationRecord {
    pub id: PublicationId,
    pub site: SiteId,
    pub kind: PublicationKind,
    pub state: PublicationState,
    pub key: IdempotencyKey,
    /// The release that the publication makes, or serves again.
    pub release: ReleaseId,
    /// The digest and the size of the manifest, once it was built.
    pub manifest: Option<(Sha256, u64)>,
    /// Why the publication failed, if it did.
    pub failure: Option<(FailureCode, String)>,
    pub requested_by: PrincipalId,
    pub requested_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A release that was published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseRecord {
    pub id: ReleaseId,
    pub site: SiteId,
    pub publication: PublicationId,
    pub manifest_sha256: Sha256,
    pub manifest_bytes: u64,
    pub documents: u32,
    pub created_at: Timestamp,
}

/// One frozen input of a publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenInput {
    pub schema: Slug,
    pub slug: Slug,
    pub schema_version: u32,
    pub fields: String,
}

/// How much a publication froze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InputTotals {
    /// The number of frozen inputs.
    pub inputs: u64,
    /// The bytes of their stored fields, together.
    pub bytes: u64,
}

/// A new revision to store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewRevision<'a> {
    pub schema_version: u32,
    pub fields: &'a str,
    pub author: PrincipalId,
    pub at: Timestamp,
}

/// The data of one tenant. Outside this crate it is reached through the
/// use cases, which ask for the permission that each of them needs.
pub(crate) struct TenantData<'a, S> {
    database: &'a S,
    tenant: TenantId,
}

fn size(row: &Row, column: &str) -> Result<u64, AppError> {
    u64::try_from(row.integer(column)?)
        .map_err(|_| AppError::Corrupt(format!("the column {column} of a stored row is no size")))
}

fn entry_of(row: &Row) -> Result<EntryRecord, AppError> {
    let ready = row
        .optional_integer("ready_revision")?
        .map(u32::try_from)
        .transpose()
        .map_err(|_| AppError::Corrupt("a stored entry has a malformed ready revision".into()))?;
    Ok(EntryRecord {
        id: parsed(row, "id")?,
        schema: parsed(row, "schema")?,
        slug: parsed(row, "slug")?,
        head_revision: count(row, "head_revision")?,
        ready_revision: ready,
        created_at: time(row, "created_at_ms")?,
        updated_at: time(row, "updated_at_ms")?,
    })
}

fn publication_of(row: &Row) -> Result<PublicationRecord, AppError> {
    let corrupt =
        |what: &str| AppError::Corrupt(format!("a stored publication has an unknown {what}"));
    let manifest = match (
        row.optional_text("manifest_sha256")?,
        row.optional_integer("manifest_bytes")?,
    ) {
        (Some(digest), Some(_)) => Some((
            Sha256::parse(digest).map_err(|_| corrupt("manifest digest"))?,
            size(row, "manifest_bytes")?,
        )),
        _ => None,
    };
    let failure = match row.optional_text("failure_code")? {
        Some(code) => Some((
            FailureCode::parse(code).ok_or_else(|| corrupt("failure code"))?,
            row.optional_text("failure_detail")?
                .unwrap_or_default()
                .to_owned(),
        )),
        None => None,
    };
    Ok(PublicationRecord {
        id: parsed(row, "id")?,
        site: parsed(row, "site_id")?,
        kind: PublicationKind::parse(row.text("kind")?).ok_or_else(|| corrupt("kind"))?,
        state: PublicationState::parse(row.text("state")?).ok_or_else(|| corrupt("state"))?,
        key: parsed(row, "idempotency_key")?,
        release: parsed(row, "release_id")?,
        manifest,
        failure,
        requested_by: parsed(row, "requested_by")?,
        requested_at: time(row, "requested_at_ms")?,
        updated_at: time(row, "updated_at_ms")?,
    })
}

fn release_of(row: &Row) -> Result<ReleaseRecord, AppError> {
    Ok(ReleaseRecord {
        id: parsed(row, "id")?,
        site: parsed(row, "site_id")?,
        publication: parsed(row, "publication_id")?,
        manifest_sha256: parsed(row, "manifest_sha256")?,
        manifest_bytes: size(row, "manifest_bytes")?,
        documents: count(row, "documents")?,
        created_at: time(row, "created_at_ms")?,
    })
}

impl<'a, S: SqlExecutor> TenantData<'a, S> {
    /// Opens the data of the tenant that the session was authorized for.
    pub fn open<P: Ports<Sql = S>>(ports: &'a P, session: &TenantSession) -> Self {
        Self {
            database: ports.tenant_database(KEY, session.placement),
            tenant: session.tenant(),
        }
    }

    /// Makes a statement with the tenant bound as `?1`, followed by
    /// `values` as `?2`, `?3`, ….
    fn prepared<const N: usize>(
        &self,
        sql: &'static Sql,
        values: [SqlValue; N],
    ) -> Result<Statement, AppError> {
        assert_scope(sql, Scope::TenantData)?;
        let mut bound = Vec::with_capacity(N + 1);
        bound.push(SqlValue::Text(self.tenant.to_string()));
        bound.extend(values);
        Ok(Statement::new(sql, bound))
    }

    async fn run<const N: usize>(
        &self,
        sql: &'static Sql,
        values: [SqlValue; N],
    ) -> Result<Outcome, AppError> {
        Ok(self.database.run(self.prepared(sql, values)?).await?)
    }

    // ------------------------------------------------------------ entries

    /// Stores a new entry with its first revision. Returns `false`, and
    /// stores nothing, when an entry of the schema has the slug.
    pub async fn insert_entry(
        &self,
        id: EntryId,
        schema: &Slug,
        slug: &Slug,
        first: NewRevision<'_>,
    ) -> Result<bool, AppError> {
        let outcomes = self
            .database
            .batch(vec![
                self.prepared(
                    &sql::INSERT_ENTRY,
                    [
                        id.to_string().into(),
                        schema.as_str().into(),
                        slug.as_str().into(),
                        first.at.into(),
                    ],
                )?,
                self.prepared(
                    &sql::INSERT_FIRST_REVISION,
                    [
                        id.to_string().into(),
                        first.schema_version.into(),
                        first.fields.into(),
                        first.author.to_string().into(),
                        first.at.into(),
                    ],
                )?,
            ])
            .await?;
        Ok(outcomes.first().is_some_and(|outcome| outcome.changes == 1))
    }

    /// Finds an entry.
    pub async fn entry(&self, id: EntryId) -> Result<Option<EntryRecord>, AppError> {
        let outcome = self.run(&sql::ENTRY, [id.to_string().into()]).await?;
        outcome.rows.first().map(entry_of).transpose()
    }

    /// The entries of the tenant, newest first.
    pub async fn entries(&self) -> Result<Listed<EntryRecord>, AppError> {
        let outcome = self
            .run(&sql::ENTRIES, [Listed::<EntryRecord>::limit()])
            .await?;
        Listed::from_rows(&outcome.rows, |row| entry_of(row).map(Some))
    }

    /// Finds one revision of an entry.
    pub async fn revision(
        &self,
        entry: EntryId,
        number: u32,
    ) -> Result<Option<RevisionRecord>, AppError> {
        let outcome = self
            .run(&sql::REVISION, [entry.to_string().into(), number.into()])
            .await?;
        outcome
            .rows
            .first()
            .map(|row| {
                Ok(RevisionRecord {
                    number: count(row, "number")?,
                    schema_version: count(row, "schema_version")?,
                    fields: row.text("fields")?.to_owned(),
                    author: parsed(row, "author_id")?,
                    created_at: time(row, "created_at_ms")?,
                })
            })
            .transpose()
    }

    /// Stores a revision after the revision `based_on`. Returns `false`,
    /// and stores nothing, when `based_on` is not the newest revision.
    pub async fn append_revision(
        &self,
        entry: EntryId,
        based_on: u32,
        revision: NewRevision<'_>,
    ) -> Result<bool, AppError> {
        let outcomes = self
            .database
            .batch(vec![
                self.prepared(
                    &sql::APPEND_REVISION,
                    [
                        entry.to_string().into(),
                        based_on.into(),
                        revision.schema_version.into(),
                        revision.fields.into(),
                        revision.author.to_string().into(),
                        revision.at.into(),
                    ],
                )?,
                self.prepared(
                    &sql::ADVANCE_HEAD,
                    [
                        entry.to_string().into(),
                        based_on.into(),
                        revision.at.into(),
                    ],
                )?,
            ])
            .await?;
        Ok(outcomes.iter().all(|outcome| outcome.changes == 1) && outcomes.len() == 2)
    }

    /// Marks a revision as the one that the next release contains, or with
    /// `None` withdraws the entry from the next release. Returns `false`
    /// when the entry or the revision does not exist.
    pub async fn mark_ready(
        &self,
        entry: EntryId,
        revision: Option<u32>,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        let outcome = match revision {
            Some(number) => {
                self.run(
                    &sql::MARK_READY,
                    [entry.to_string().into(), number.into(), now.into()],
                )
                .await?
            }
            None => {
                self.run(&sql::WITHDRAW, [entry.to_string().into(), now.into()])
                    .await?
            }
        };
        Ok(outcome.changes == 1)
    }

    // ------------------------------------------------------- publications

    /// Finds a publication.
    pub async fn publication(
        &self,
        id: PublicationId,
    ) -> Result<Option<PublicationRecord>, AppError> {
        let outcome = self.run(&sql::PUBLICATION, [id.to_string().into()]).await?;
        outcome.rows.first().map(publication_of).transpose()
    }

    /// Finds the publication of a site that was requested with a key.
    pub async fn publication_by_key(
        &self,
        site: SiteId,
        key: &IdempotencyKey,
    ) -> Result<Option<PublicationRecord>, AppError> {
        let outcome = self
            .run(
                &sql::PUBLICATION_BY_KEY,
                [site.to_string().into(), key.as_str().into()],
            )
            .await?;
        outcome.rows.first().map(publication_of).transpose()
    }

    /// The publication of a site that is not finished, if there is one.
    pub async fn open_publication(
        &self,
        site: SiteId,
    ) -> Result<Option<PublicationRecord>, AppError> {
        let outcome = self
            .run(&sql::OPEN_PUBLICATION, [site.to_string().into()])
            .await?;
        outcome.rows.first().map(publication_of).transpose()
    }

    /// The publications of a site, newest first.
    pub async fn publications(&self, site: SiteId) -> Result<Listed<PublicationRecord>, AppError> {
        let outcome = self
            .run(
                &sql::PUBLICATIONS,
                [
                    site.to_string().into(),
                    Listed::<PublicationRecord>::limit(),
                ],
            )
            .await?;
        Listed::from_rows(&outcome.rows, |row| publication_of(row).map(Some))
    }

    /// Stores a new publication and, for a publish, freezes its inputs, in
    /// one transaction. Returns `false`, and stores nothing, when the site
    /// has a publication that is not finished or one with the same key.
    ///
    /// At most `most_inputs` entries are frozen.
    pub async fn insert_publication(
        &self,
        new: &PublicationRecord,
        most_inputs: usize,
    ) -> Result<bool, AppError> {
        let (manifest_sha256, manifest_bytes) = match &new.manifest {
            Some((sha256, bytes)) => (
                Some(sha256.to_string()),
                Some(i64::try_from(*bytes).unwrap_or(i64::MAX)),
            ),
            None => (None, None),
        };
        let outcomes = self
            .database
            .batch(vec![
                self.prepared(
                    &sql::INSERT_PUBLICATION,
                    [
                        new.id.to_string().into(),
                        new.site.to_string().into(),
                        new.kind.name().into(),
                        new.key.as_str().into(),
                        new.release.to_string().into(),
                        new.requested_by.to_string().into(),
                        new.requested_at.into(),
                        manifest_sha256.into(),
                        manifest_bytes.into(),
                    ],
                )?,
                self.prepared(
                    &sql::FREEZE_INPUTS,
                    [new.id.to_string().into(), most_inputs.into()],
                )?,
            ])
            .await?;
        Ok(outcomes.first().is_some_and(|outcome| outcome.changes == 1))
    }

    /// How much a publication froze, without reading any of it.
    pub async fn input_totals(&self, publication: PublicationId) -> Result<InputTotals, AppError> {
        let outcome = self
            .run(&sql::INPUT_TOTALS, [publication.to_string().into()])
            .await?;
        let row = outcome
            .rows
            .first()
            .ok_or_else(|| AppError::Corrupt("a count returned no row".into()))?;
        Ok(InputTotals {
            inputs: size(row, "inputs")?,
            bytes: size(row, "bytes")?,
        })
    }

    /// The frozen inputs of a publication, in the order of schema and slug,
    /// and at most `most` of them. A caller measures the publication with
    /// [`Self::input_totals`] first, and reads its inputs only when they are
    /// few and small enough to be read.
    pub async fn inputs(
        &self,
        publication: PublicationId,
        most: usize,
    ) -> Result<Vec<FrozenInput>, AppError> {
        let outcome = self
            .run(&sql::INPUTS, [publication.to_string().into(), most.into()])
            .await?;
        outcome
            .rows
            .iter()
            .map(|row| {
                Ok(FrozenInput {
                    schema: parsed(row, "schema")?,
                    slug: parsed(row, "slug")?,
                    schema_version: count(row, "schema_version")?,
                    fields: row.text("fields")?.to_owned(),
                })
            })
            .collect()
    }

    /// Moves a publication from one state to the next. Returns `false`,
    /// and changes nothing, when the publication is not in the state
    /// `from`: somebody else moved it.
    pub async fn set_state(
        &self,
        publication: PublicationId,
        from: PublicationState,
        to: PublicationState,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        let outcome = self
            .run(
                &sql::SET_STATE,
                [
                    publication.to_string().into(),
                    from.name().into(),
                    to.name().into(),
                    now.into(),
                ],
            )
            .await?;
        Ok(outcome.changes == 1)
    }

    /// Records the manifest that was built and moves from building to
    /// uploading. Returns `false` when the publication is not building.
    pub async fn set_built(
        &self,
        publication: PublicationId,
        manifest_sha256: &Sha256,
        manifest_bytes: u64,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        let bytes = i64::try_from(manifest_bytes).unwrap_or(i64::MAX);
        let outcome = self
            .run(
                &sql::SET_BUILT,
                [
                    publication.to_string().into(),
                    manifest_sha256.to_string().into(),
                    bytes.into(),
                    now.into(),
                ],
            )
            .await?;
        Ok(outcome.changes == 1)
    }

    /// Ends a publication as failed, because of what was found while it
    /// was in the state `found_in`. Returns `false`, and changes nothing,
    /// when the publication is not in that state any more: somebody else
    /// moved it, and the finding says nothing about where it is now.
    ///
    /// A publication fails before activation only. From activation on the
    /// pointer of its site may name its release, and "failed" would say
    /// that the site serves what it served before.
    pub async fn fail(
        &self,
        publication: PublicationId,
        found_in: PublicationState,
        code: FailureCode,
        detail: &str,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        if !found_in.can_fail() {
            return Err(AppError::Corrupt(format!(
                "a publication was to fail in the state {found_in}"
            )));
        }
        let outcome = self
            .run(
                &sql::FAIL,
                [
                    publication.to_string().into(),
                    found_in.name().into(),
                    code.name().into(),
                    detail.into(),
                    now.into(),
                ],
            )
            .await?;
        Ok(outcome.changes == 1)
    }

    /// Gives up a publication that has not reached activation. Returns
    /// `false`, and changes nothing, from activation on.
    pub async fn abandon(
        &self,
        publication: PublicationId,
        detail: &str,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        let outcome = self
            .run(
                &sql::ABANDON,
                [publication.to_string().into(), detail.into(), now.into()],
            )
            .await?;
        Ok(outcome.changes == 1)
    }

    /// Ends a publication as published and, for a publish, records its
    /// release, in one transaction. Returns `false` when the publication is
    /// not activating.
    pub async fn complete(
        &self,
        publication: &PublicationRecord,
        now: Timestamp,
    ) -> Result<bool, AppError> {
        let mut statements = Vec::with_capacity(2);
        if publication.kind == PublicationKind::Publish {
            statements.push(self.prepared(
                &sql::INSERT_RELEASE,
                [publication.id.to_string().into(), now.into()],
            )?);
        }
        statements.push(self.prepared(
            &sql::SET_PUBLISHED,
            [publication.id.to_string().into(), now.into()],
        )?);
        let outcomes = self.database.batch(statements).await?;
        Ok(outcomes.last().is_some_and(|outcome| outcome.changes == 1))
    }

    // ----------------------------------------------------------- releases

    /// Finds a release.
    pub async fn release(&self, id: ReleaseId) -> Result<Option<ReleaseRecord>, AppError> {
        let outcome = self.run(&sql::RELEASE, [id.to_string().into()]).await?;
        outcome.rows.first().map(release_of).transpose()
    }

    /// The releases of a site, newest first.
    pub async fn releases(&self, site: SiteId) -> Result<Listed<ReleaseRecord>, AppError> {
        let outcome = self
            .run(
                &sql::RELEASES,
                [site.to_string().into(), Listed::<ReleaseRecord>::limit()],
            )
            .await?;
        Listed::from_rows(&outcome.rows, |row| release_of(row).map(Some))
    }
}
