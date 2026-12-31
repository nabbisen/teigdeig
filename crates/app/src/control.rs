//! Use cases of the control plane: principals, tenants, members, hostnames.
//!
//! Several of these touch the registry and the bucket, which cannot be one
//! transaction. Each is written as an ordered sequence in which every
//! intermediate state is safe and every step can be repeated (decision
//! record 0009). The order is stated where it matters.

use teigdeig_core::authz::{Membership, OperatorAccess, Permission, Role, TenantState, authorize};
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{PrincipalId, ReleaseId, SiteId, TenantId};
use teigdeig_core::release::{HostBinding, SitePointer, keys};
use teigdeig_core::slug::Slug;
use teigdeig_core::text;

use crate::error::{AppError, Conflict};
use crate::list::Listed;
use crate::ports::{Bucket, Created, NewObject, Placement, Ports};
use crate::registry::{
    self, HostRecord, PrincipalRecord, SiteRecord, TenantMembership, TenantRecord,
};
use crate::tenant_data::TenantSession;

/// The largest number of characters of a name for people.
pub const MAX_NAME_CHARS: usize = 100;

/// The slug of the site that every tenant starts with.
const FIRST_SITE_SLUG: &str = "main";

/// Checks a name for people: not blank, not too long, one line of plain
/// text. Spaces around the name are not part of it.
fn name(field: &str, written: &str) -> Result<String, AppError> {
    let trimmed = written.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid(field, "the name is empty"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::invalid(
            field,
            format!("the name has more than {MAX_NAME_CHARS} characters"),
        ));
    }
    if let Some(problem) = text::problem(trimmed, false) {
        return Err(AppError::invalid(field, format!("the name {problem}")));
    }
    Ok(trimmed.to_owned())
}

/// Hostnames that cannot be bound to a site: the studio's own, and every
/// name under the suffixes that the platform keeps for itself (decision
/// record 0012).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReservedHostnames {
    pub exact: Vec<Hostname>,
    pub suffixes: Vec<Hostname>,
}

impl ReservedHostnames {
    /// Whether the hostname is reserved.
    #[must_use]
    pub fn contains(&self, hostname: &Hostname) -> bool {
        self.exact.contains(hostname)
            || self.suffixes.iter().any(|suffix| hostname.is_under(suffix))
    }
}

// -------------------------------------------------------------- sessions

/// Asks the registry whether a principal is a member of a tenant, and opens
/// a session if it is.
///
/// This is the one place where a session is made, and the one place that
/// calls [`authorize`]: what it decides on is what the registry holds at
/// this moment, and nothing that a caller could bring along.
///
/// A tenant that does not exist and a tenant that the principal is not a
/// member of are the same refusal, found by the same statement (decision
/// record 0010).
pub async fn open_session<P: Ports>(
    ports: &P,
    principal: PrincipalId,
    tenant: TenantId,
) -> Result<TenantSession, AppError> {
    let (state, placement, role) = registry::session(ports.registry().open(), tenant, principal)
        .await?
        .ok_or_else(AppError::not_found)?;
    let membership = Membership {
        tenant,
        principal,
        role,
    };
    let access = authorize(tenant, state, principal, Some(membership))?;
    Ok(TenantSession::new(access, placement))
}

// ------------------------------------------------------------ principals

/// Records a new principal.
pub async fn create_principal<P: Ports>(
    ports: &P,
    _operator: &OperatorAccess,
    display_name: &str,
) -> Result<PrincipalRecord, AppError> {
    let now = ports.now();
    let principal = PrincipalRecord {
        id: PrincipalId::from_parts(now, ports.random()),
        display_name: name("display_name", display_name)?,
        created_at: now,
    };
    registry::insert_principal(ports.registry().open(), &principal).await?;
    Ok(principal)
}

/// Finds a principal. This is what sign-in asks: a request acts for a
/// principal that exists.
pub async fn principal<P: Ports>(
    ports: &P,
    id: PrincipalId,
) -> Result<Option<PrincipalRecord>, AppError> {
    registry::principal(ports.registry().open(), id).await
}

/// The tenants that a principal is a member of, with the role in each.
///
/// The answer is for the principal itself: a caller passes the principal
/// that it signed in, and no other.
pub async fn tenants_of<P: Ports>(
    ports: &P,
    principal: PrincipalId,
) -> Result<Listed<TenantMembership>, AppError> {
    registry::tenants_of_principal(ports.registry().open(), principal).await
}

// --------------------------------------------------------------- tenants

/// What an operator gives to create a tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTenant {
    pub slug: Slug,
    pub name: String,
    /// The principal who becomes the first owner.
    pub owner: PrincipalId,
}

/// A tenant with its first site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedTenant {
    pub tenant: TenantRecord,
    pub site: SiteRecord,
}

/// Creates a tenant with its first site and its first owner.
///
/// The order matters. The pointer of the site is written to the bucket
/// *before* the site is recorded in the registry. The key of the pointer is
/// made of two new identifiers, so nothing can be there, and until the row
/// exists nothing can refer to the site. From the moment the site exists,
/// its pointer exists, and it is never written again without the condition
/// that it is still the version that the writer read.
///
/// The slug is looked up before anything is written, so a slug that is
/// taken costs nothing. What can still be left behind is a pointer that
/// nothing refers to: when this function stops between its two writes, or
/// when two requests for the same slug pass the lookup at the same moment.
/// Such a pointer is under identifiers that are never made again.
pub async fn create_tenant<P: Ports>(
    ports: &P,
    _operator: &OperatorAccess,
    new: NewTenant,
) -> Result<CreatedTenant, AppError> {
    let tenant_name = name("name", &new.name)?;
    if registry::principal(ports.registry().open(), new.owner)
        .await?
        .is_none()
    {
        return Err(AppError::invalid("owner", "there is no such principal"));
    }
    if let Some(tenant) = registry::tenant_by_slug(ports.registry().open(), &new.slug).await? {
        return Err(Conflict::TenantSlugTaken { tenant }.into());
    }
    let site_slug = Slug::parse(FIRST_SITE_SLUG)
        .map_err(|error| AppError::Corrupt(format!("the slug of the first site: {error}")))?;

    let now = ports.now();
    let tenant = TenantRecord {
        id: TenantId::from_parts(now, ports.random()),
        slug: new.slug,
        name: tenant_name.clone(),
        state: TenantState::Active,
        placement: Placement::Shared,
        created_at: now,
    };
    let site = SiteRecord {
        tenant: tenant.id,
        id: SiteId::from_parts(now, ports.random()),
        slug: site_slug,
        name: tenant_name,
        created_at: now,
    };

    let pointer = SitePointer::initial(tenant.id, site.id, now).to_bytes();
    match ports
        .published()
        .open()
        .create(
            &keys::pointer(tenant.id, site.id),
            NewObject::json(&pointer),
        )
        .await?
    {
        Created::Stored => {}
        Created::AlreadyExists => {
            return Err(AppError::Corrupt("a new site already has a pointer".into()));
        }
    }
    if registry::insert_tenant(ports.registry().open(), &tenant, &site, new.owner).await? {
        return Ok(CreatedTenant { tenant, site });
    }
    // Nothing was recorded: another request took the slug after the lookup.
    match registry::tenant_by_slug(ports.registry().open(), &tenant.slug).await? {
        Some(tenant) => Err(Conflict::TenantSlugTaken { tenant }.into()),
        None => Err(AppError::Corrupt(
            "a tenant was refused for a slug that no tenant has".into(),
        )),
    }
}

/// A site with what the public sees of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteStatus {
    pub site: SiteRecord,
    pub hostnames: Listed<Hostname>,
    /// How often the pointer of the site was replaced.
    pub generation: u64,
    /// The release that the site serves, read from the pointer itself:
    /// this is what the public gets, whatever the database says.
    pub active_release: Option<ReleaseId>,
}

/// A tenant with its sites, as one of its members sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantOverview {
    pub tenant: TenantRecord,
    /// The role of the member who asked.
    pub role: Role,
    /// What the member can do now: the permissions of the role, without
    /// those that the state of the tenant takes away.
    pub permissions: Vec<Permission>,
    pub sites: Listed<SiteStatus>,
}

/// Reads the pointer of a site.
pub(crate) async fn read_pointer<B: Bucket>(
    bucket: &B,
    tenant: TenantId,
    site: SiteId,
) -> Result<(SitePointer, String), AppError> {
    let object = bucket
        .get(&keys::pointer(tenant, site))
        .await?
        .ok_or_else(|| AppError::Corrupt("a site has no pointer in the bucket".into()))?;
    let pointer = SitePointer::from_bytes(&object.body)
        .map_err(|error| AppError::Corrupt(format!("the pointer of a site: {error}")))?;
    if pointer.tenant != tenant || pointer.site != site {
        return Err(AppError::Corrupt(
            "the pointer of a site names another site".into(),
        ));
    }
    Ok((pointer, object.info.etag))
}

async fn site_status<P: Ports>(ports: &P, site: SiteRecord) -> Result<SiteStatus, AppError> {
    let hostnames =
        registry::hostnames_of_site(ports.registry().open(), site.tenant, site.id).await?;
    let (pointer, _) = read_pointer(ports.published().open(), site.tenant, site.id).await?;
    Ok(SiteStatus {
        site,
        hostnames,
        generation: pointer.generation,
        active_release: pointer.active.map(|active| active.release),
    })
}

/// The tenant of a session, with its sites and what they serve.
///
/// The tenant is read here, for the session: a caller cannot show one
/// tenant and name another.
pub async fn overview<P: Ports>(
    ports: &P,
    session: &TenantSession,
) -> Result<TenantOverview, AppError> {
    session.require(Permission::TenantRead)?;
    let tenant = registry::tenant(ports.registry().open(), session.tenant())
        .await?
        .ok_or_else(|| AppError::Corrupt("the tenant of a session is not there".into()))?;
    let found = registry::sites(ports.registry().open(), session.tenant()).await?;
    let mut sites = Vec::with_capacity(found.items.len());
    for site in found.items {
        sites.push(site_status(ports, site).await?);
    }
    Ok(TenantOverview {
        tenant,
        role: session.access().role(),
        permissions: session.access().permissions().collect(),
        sites: Listed {
            items: sites,
            complete: found.complete,
        },
    })
}

/// Finds a site of the session's tenant.
pub(crate) async fn site_of_session<P: Ports>(
    ports: &P,
    session: &TenantSession,
    site: SiteId,
) -> Result<SiteRecord, AppError> {
    registry::site(ports.registry().open(), session.tenant(), site)
        .await?
        .ok_or_else(AppError::not_found)
}

// --------------------------------------------------------------- members

/// Adds a member to the session's tenant, or changes a role.
///
/// The principal is a value of the request, not the thing that the request
/// is about: one that does not exist is an invalid value, and is named.
pub async fn set_tenant_member<P: Ports>(
    ports: &P,
    session: &TenantSession,
    principal: PrincipalId,
    role: Role,
) -> Result<Membership, AppError> {
    session.require(Permission::MembersManage)?;
    let member = Membership {
        tenant: session.tenant(),
        principal,
        role,
    };
    if registry::principal(ports.registry().open(), principal)
        .await?
        .is_none()
    {
        return Err(AppError::invalid("principal", "there is no such principal"));
    }
    if registry::set_member(ports.registry().open(), member, ports.now()).await? {
        Ok(member)
    } else {
        Err(Conflict::LastOwner.into())
    }
}

/// The members of the session's tenant.
pub async fn members<P: Ports>(
    ports: &P,
    session: &TenantSession,
) -> Result<Listed<Membership>, AppError> {
    session.require(Permission::MembersRead)?;
    registry::members(ports.registry().open(), session.tenant()).await
}

// ------------------------------------------------------------- hostnames

/// Binds a hostname to a site.
///
/// In 0.1.0 this is an operator's action: nothing yet proves that a tenant
/// controls a domain (decision record 0012).
///
/// The registry is written first and decides who holds the name. The copy
/// in the bucket is written second, only if there is none, and only for the
/// row that the registry holds. If this function stops between the two
/// steps, the hostname is held and not served; calling it again with the
/// same hostname and the same site writes the copy.
pub async fn bind_hostname<P: Ports>(
    ports: &P,
    _operator: &OperatorAccess,
    reserved: &ReservedHostnames,
    binding: HostRecord,
) -> Result<HostRecord, AppError> {
    if reserved.contains(&binding.hostname) {
        return Err(AppError::invalid(
            "hostname",
            "the hostname is reserved for the platform",
        ));
    }
    // A site is named by its tenant and its identifier together. The
    // operator may know every tenant, so the refusal says what is wrong.
    if registry::site(ports.registry().open(), binding.tenant, binding.site)
        .await?
        .is_none()
    {
        return Err(AppError::invalid("site", "the tenant has no such site"));
    }

    if !registry::insert_hostname(ports.registry().open(), &binding, ports.now()).await? {
        // The hostname is held. Holding it for the same site is not a
        // conflict: it is this request, made again.
        let held = registry::hostname(ports.registry().open(), &binding.hostname).await?;
        if held.as_ref() != Some(&binding) {
            return Err(Conflict::HostnameTaken.into());
        }
    }

    let copy = HostBinding::new(binding.hostname.clone(), binding.tenant, binding.site).to_bytes();
    let key = keys::host(&binding.hostname);
    if ports
        .published()
        .open()
        .create(&key, NewObject::json(&copy))
        .await?
        == Created::AlreadyExists
    {
        // 0.1.0 never removes a binding, so a copy that is already there
        // must be the copy of this row.
        let existing = ports.published().open().get(&key).await?;
        if existing.map(|object| object.body) != Some(copy) {
            return Err(AppError::Corrupt(
                "the bucket holds a binding that the registry does not".into(),
            ));
        }
    }
    Ok(binding)
}
