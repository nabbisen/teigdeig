//! Reading and writing the registry (decision record 0009).
//!
//! The registry answers "who is who, and whose is what": principals,
//! tenants, sites, memberships and hostnames. It holds no content.
//!
//! The records are public. The functions are not: outside this crate the
//! registry is reached through the use cases, which ask for proof of access.

use teigdeig_core::authz::{Membership, Role, TenantState};
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{PrincipalId, SiteId, TenantId};
use teigdeig_core::slug::Slug;
use teigdeig_core::time::Timestamp;

use crate::error::AppError;
use crate::list::Listed;
use crate::ports::{
    Outcome, Placement, Row, SqlExecutor, SqlValue, Statement, assert_scope, statement,
};
use crate::statements::{self as sql, Scope, Sql};

/// A principal, as the registry records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalRecord {
    pub id: PrincipalId,
    pub display_name: String,
    pub created_at: Timestamp,
}

/// A tenant, as the registry records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantRecord {
    pub id: TenantId,
    pub slug: Slug,
    pub name: String,
    pub state: TenantState,
    pub placement: Placement,
    pub created_at: Timestamp,
}

/// A site, as the registry records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteRecord {
    pub tenant: TenantId,
    pub id: SiteId,
    pub slug: Slug,
    pub name: String,
    pub created_at: Timestamp,
}

/// A tenant that a principal is a member of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantMembership {
    pub tenant: TenantId,
    pub slug: Slug,
    pub name: String,
    pub state: TenantState,
    pub role: Role,
}

/// The binding of a hostname, as the registry records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRecord {
    pub hostname: Hostname,
    pub tenant: TenantId,
    pub site: SiteId,
}

/// Reads a column that holds the one spelling of a value.
pub(crate) fn parsed<T: core::str::FromStr>(row: &Row, column: &str) -> Result<T, AppError> {
    row.text(column)?
        .parse()
        .map_err(|_| AppError::Corrupt(format!("the column {column} of a stored row is malformed")))
}

/// Reads a column that holds a time.
pub(crate) fn time(row: &Row, column: &str) -> Result<Timestamp, AppError> {
    Timestamp::from_millis(row.integer(column)?)
        .ok_or_else(|| AppError::Corrupt(format!("the column {column} of a stored row is no time")))
}

/// Reads a column that holds a small count.
pub(crate) fn count(row: &Row, column: &str) -> Result<u32, AppError> {
    u32::try_from(row.integer(column)?)
        .map_err(|_| AppError::Corrupt(format!("the column {column} of a stored row is no count")))
}

async fn run<S: SqlExecutor, const N: usize>(
    registry: &S,
    sql: &'static Sql,
    values: [SqlValue; N],
) -> Result<Outcome, AppError> {
    assert_scope(sql, Scope::Registry)?;
    Ok(registry.run(statement(sql, values)).await?)
}

fn prepared<const N: usize>(
    sql: &'static Sql,
    values: [SqlValue; N],
) -> Result<Statement, AppError> {
    assert_scope(sql, Scope::Registry)?;
    Ok(statement(sql, values))
}

fn principal_of(row: &Row) -> Result<PrincipalRecord, AppError> {
    Ok(PrincipalRecord {
        id: parsed(row, "id")?,
        display_name: row.text("display_name")?.to_owned(),
        created_at: time(row, "created_at_ms")?,
    })
}

fn tenant_of(row: &Row) -> Result<TenantRecord, AppError> {
    let corrupt = |what: &str| AppError::Corrupt(format!("a stored tenant has an unknown {what}"));
    Ok(TenantRecord {
        id: parsed(row, "id")?,
        slug: parsed(row, "slug")?,
        name: row.text("name")?.to_owned(),
        state: TenantState::parse(row.text("state")?).ok_or_else(|| corrupt("state"))?,
        placement: Placement::parse(row.text("placement")?).ok_or_else(|| corrupt("placement"))?,
        created_at: time(row, "created_at_ms")?,
    })
}

fn site_of(tenant: TenantId, row: &Row) -> Result<SiteRecord, AppError> {
    Ok(SiteRecord {
        tenant,
        id: parsed(row, "id")?,
        slug: parsed(row, "slug")?,
        name: row.text("name")?.to_owned(),
        created_at: time(row, "created_at_ms")?,
    })
}

/// Records a principal.
pub(crate) async fn insert_principal<S: SqlExecutor>(
    registry: &S,
    principal: &PrincipalRecord,
) -> Result<(), AppError> {
    run(
        registry,
        &sql::INSERT_PRINCIPAL,
        [
            principal.id.to_string().into(),
            principal.display_name.as_str().into(),
            principal.created_at.into(),
        ],
    )
    .await?;
    Ok(())
}

/// Finds a principal.
pub(crate) async fn principal<S: SqlExecutor>(
    registry: &S,
    id: PrincipalId,
) -> Result<Option<PrincipalRecord>, AppError> {
    let outcome = run(registry, &sql::PRINCIPAL, [id.to_string().into()]).await?;
    outcome.rows.first().map(principal_of).transpose()
}

/// Records a tenant, its first site and its first owner, in one
/// transaction. Returns `false`, and records nothing, when another tenant
/// has the slug.
pub(crate) async fn insert_tenant<S: SqlExecutor>(
    registry: &S,
    tenant: &TenantRecord,
    site: &SiteRecord,
    owner: PrincipalId,
) -> Result<bool, AppError> {
    let tenant_id = tenant.id.to_string();
    let outcomes = registry
        .batch(vec![
            prepared(
                &sql::INSERT_TENANT,
                [
                    tenant_id.as_str().into(),
                    tenant.slug.as_str().into(),
                    tenant.name.as_str().into(),
                    tenant.placement.name().into(),
                    tenant.created_at.into(),
                ],
            )?,
            prepared(
                &sql::INSERT_SITE,
                [
                    tenant_id.as_str().into(),
                    site.id.to_string().into(),
                    site.slug.as_str().into(),
                    site.name.as_str().into(),
                    site.created_at.into(),
                ],
            )?,
            prepared(
                &sql::INSERT_OWNER,
                [
                    tenant_id.as_str().into(),
                    owner.to_string().into(),
                    tenant.created_at.into(),
                ],
            )?,
        ])
        .await?;
    Ok(outcomes.first().is_some_and(|outcome| outcome.changes == 1))
}

/// Finds a tenant.
pub(crate) async fn tenant<S: SqlExecutor>(
    registry: &S,
    id: TenantId,
) -> Result<Option<TenantRecord>, AppError> {
    let outcome = run(registry, &sql::TENANT, [id.to_string().into()]).await?;
    outcome.rows.first().map(tenant_of).transpose()
}

/// Finds the tenant that has a slug.
pub(crate) async fn tenant_by_slug<S: SqlExecutor>(
    registry: &S,
    slug: &Slug,
) -> Result<Option<TenantId>, AppError> {
    let outcome = run(registry, &sql::TENANT_BY_SLUG, [slug.as_str().into()]).await?;
    outcome
        .rows
        .first()
        .map(|row| parsed(row, "id"))
        .transpose()
}

/// What a session is made of: the state of a tenant, where its data lives,
/// and the role of a principal in it.
///
/// `None` when the tenant does not exist, and when the principal is not a
/// member of it. The two are one answer of one statement: a caller of this
/// function cannot tell them apart, and neither can anybody who measures
/// how long it takes (decision record 0010).
pub(crate) async fn session<S: SqlExecutor>(
    registry: &S,
    tenant: TenantId,
    principal: PrincipalId,
) -> Result<Option<(TenantState, Placement, Role)>, AppError> {
    let outcome = run(
        registry,
        &sql::SESSION,
        [tenant.to_string().into(), principal.to_string().into()],
    )
    .await?;
    let Some(row) = outcome.rows.first() else {
        return Ok(None);
    };
    // An unknown role is no role: the row is treated as absent, and the
    // principal is refused (decision record 0010).
    let Some(role) = Role::parse(row.text("role")?) else {
        return Ok(None);
    };
    let corrupt = |what: &str| AppError::Corrupt(format!("a stored tenant has an unknown {what}"));
    Ok(Some((
        TenantState::parse(row.text("state")?).ok_or_else(|| corrupt("state"))?,
        Placement::parse(row.text("placement")?).ok_or_else(|| corrupt("placement"))?,
        role,
    )))
}

/// The sites of a tenant.
pub(crate) async fn sites<S: SqlExecutor>(
    registry: &S,
    tenant: TenantId,
) -> Result<Listed<SiteRecord>, AppError> {
    let outcome = run(
        registry,
        &sql::SITES,
        [tenant.to_string().into(), Listed::<SiteRecord>::limit()],
    )
    .await?;
    Listed::from_rows(&outcome.rows, |row| site_of(tenant, row).map(Some))
}

/// Finds a site of a tenant.
pub(crate) async fn site<S: SqlExecutor>(
    registry: &S,
    tenant: TenantId,
    id: SiteId,
) -> Result<Option<SiteRecord>, AppError> {
    let outcome = run(
        registry,
        &sql::SITE,
        [tenant.to_string().into(), id.to_string().into()],
    )
    .await?;
    outcome
        .rows
        .first()
        .map(|row| site_of(tenant, row))
        .transpose()
}

/// The members of a tenant.
pub(crate) async fn members<S: SqlExecutor>(
    registry: &S,
    tenant: TenantId,
) -> Result<Listed<Membership>, AppError> {
    let outcome = run(
        registry,
        &sql::MEMBERS,
        [tenant.to_string().into(), Listed::<Membership>::limit()],
    )
    .await?;
    Listed::from_rows(&outcome.rows, |row| {
        // An unknown role is no role, as everywhere.
        let Some(role) = Role::parse(row.text("role")?) else {
            return Ok(None);
        };
        Ok(Some(Membership {
            tenant,
            principal: parsed(row, "principal_id")?,
            role,
        }))
    })
}

/// The tenants that a principal is a member of.
pub(crate) async fn tenants_of_principal<S: SqlExecutor>(
    registry: &S,
    principal: PrincipalId,
) -> Result<Listed<TenantMembership>, AppError> {
    let outcome = run(
        registry,
        &sql::TENANTS_OF_PRINCIPAL,
        [
            principal.to_string().into(),
            Listed::<TenantMembership>::limit(),
        ],
    )
    .await?;
    Listed::from_rows(&outcome.rows, |row| {
        let (Some(role), Some(state)) = (
            Role::parse(row.text("role")?),
            TenantState::parse(row.text("state")?),
        ) else {
            // An unknown role is no role, as everywhere.
            return Ok(None);
        };
        Ok(Some(TenantMembership {
            tenant: parsed(row, "tenant_id")?,
            slug: parsed(row, "slug")?,
            name: row.text("name")?.to_owned(),
            state,
            role,
        }))
    })
}

/// Adds a member or changes a role. Returns `false`, and changes nothing,
/// when the change would leave the tenant without an owner.
pub(crate) async fn set_member<S: SqlExecutor>(
    registry: &S,
    member: Membership,
    now: Timestamp,
) -> Result<bool, AppError> {
    let outcome = run(
        registry,
        &sql::SET_MEMBER,
        [
            member.tenant.to_string().into(),
            member.principal.to_string().into(),
            member.role.name().into(),
            now.into(),
        ],
    )
    .await?;
    Ok(outcome.changes == 1)
}

/// Finds the binding of a hostname.
pub(crate) async fn hostname<S: SqlExecutor>(
    registry: &S,
    hostname: &Hostname,
) -> Result<Option<HostRecord>, AppError> {
    let outcome = run(registry, &sql::HOSTNAME, [hostname.as_str().into()]).await?;
    outcome
        .rows
        .first()
        .map(|row| {
            Ok(HostRecord {
                hostname: parsed(row, "hostname")?,
                tenant: parsed(row, "tenant_id")?,
                site: parsed(row, "site_id")?,
            })
        })
        .transpose()
}

/// Binds a hostname to a site. Returns `false`, and changes nothing, when
/// the hostname is already bound or the site does not exist.
pub(crate) async fn insert_hostname<S: SqlExecutor>(
    registry: &S,
    binding: &HostRecord,
    now: Timestamp,
) -> Result<bool, AppError> {
    let outcome = run(
        registry,
        &sql::INSERT_HOSTNAME,
        [
            binding.hostname.as_str().into(),
            binding.tenant.to_string().into(),
            binding.site.to_string().into(),
            now.into(),
        ],
    )
    .await?;
    Ok(outcome.changes == 1)
}

/// The hostnames of a site.
pub(crate) async fn hostnames_of_site<S: SqlExecutor>(
    registry: &S,
    tenant: TenantId,
    site: SiteId,
) -> Result<Listed<Hostname>, AppError> {
    let outcome = run(
        registry,
        &sql::HOSTNAMES_OF_SITE,
        [
            tenant.to_string().into(),
            site.to_string().into(),
            Listed::<Hostname>::limit(),
        ],
    )
    .await?;
    Listed::from_rows(&outcome.rows, |row| parsed(row, "hostname").map(Some))
}
