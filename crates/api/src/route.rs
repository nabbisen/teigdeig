//! Paths and methods, and what a caller needs for each.
//!
//! A path is a route or it is nothing. An identifier in a path that is not
//! spelled as an identifier makes the path nothing, exactly as an identifier
//! that names nothing does: a caller cannot tell the two apart.
//!
//! One part of one path is not an identifier but a value: the hostname of
//! `/v0/hostnames/{hostname}`, which the request is to bind. It is read
//! where the route is answered, so that a hostname that cannot be bound is
//! named as an invalid value and not passed off as an address that does
//! not exist.

use teigdeig_core::authz::Permission;
use teigdeig_core::id::{EntryId, PrincipalId, PublicationId, SiteId, TenantId};

#[cfg(test)]
mod tests;

/// A method that some route answers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    Get,
    Post,
    Put,
}

impl Method {
    /// Method names are case-sensitive (RFC 9110).
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            _ => None,
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
        }
    }
}

/// Everything that the studio has an address for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Route {
    /// `/v0/me`
    Me,
    /// `/v0/schemas`
    Schemas,
    /// `/v0/principals`
    Principals,
    /// `/v0/tenants`
    Tenants,
    /// `/v0/hostnames/{hostname}`, with the hostname as it was written.
    Hostname(String),
    /// `/v0/tenants/{tenant}`
    Tenant(TenantId),
    /// `/v0/tenants/{tenant}/members`
    Members(TenantId),
    /// `/v0/tenants/{tenant}/members/{principal}`
    Member(TenantId, PrincipalId),
    /// `/v0/tenants/{tenant}/entries`
    Entries(TenantId),
    /// `/v0/tenants/{tenant}/entries/{entry}`
    Entry(TenantId, EntryId),
    /// `/v0/tenants/{tenant}/entries/{entry}/revisions`
    Revisions(TenantId, EntryId),
    /// `/v0/tenants/{tenant}/entries/{entry}/ready`
    Ready(TenantId, EntryId),
    /// `/v0/tenants/{tenant}/sites/{site}/publications`
    Publications(TenantId, SiteId),
    /// `/v0/tenants/{tenant}/sites/{site}/releases`
    Releases(TenantId, SiteId),
    /// `/v0/tenants/{tenant}/publications/{publication}`
    Publication(TenantId, PublicationId),
    /// `/v0/tenants/{tenant}/publications/{publication}/abandon`
    Abandon(TenantId, PublicationId),
}

impl Route {
    /// Reads a path. A trailing slash, an empty segment and an escaped
    /// character are not part of any route.
    pub(crate) fn parse(path: &str) -> Option<Self> {
        let segments: Vec<&str> = path.strip_prefix("/v0/")?.split('/').collect();
        let route = match segments.as_slice() {
            ["me"] => Self::Me,
            ["schemas"] => Self::Schemas,
            ["principals"] => Self::Principals,
            ["tenants"] => Self::Tenants,
            ["hostnames", hostname] if !hostname.is_empty() => {
                Self::Hostname((*hostname).to_owned())
            }
            ["tenants", tenant] => Self::Tenant(tenant.parse().ok()?),
            ["tenants", tenant, "members"] => Self::Members(tenant.parse().ok()?),
            ["tenants", tenant, "members", principal] => {
                Self::Member(tenant.parse().ok()?, principal.parse().ok()?)
            }
            ["tenants", tenant, "entries"] => Self::Entries(tenant.parse().ok()?),
            ["tenants", tenant, "entries", entry] => {
                Self::Entry(tenant.parse().ok()?, entry.parse().ok()?)
            }
            ["tenants", tenant, "entries", entry, "revisions"] => {
                Self::Revisions(tenant.parse().ok()?, entry.parse().ok()?)
            }
            ["tenants", tenant, "entries", entry, "ready"] => {
                Self::Ready(tenant.parse().ok()?, entry.parse().ok()?)
            }
            ["tenants", tenant, "sites", site, "publications"] => {
                Self::Publications(tenant.parse().ok()?, site.parse().ok()?)
            }
            ["tenants", tenant, "sites", site, "releases"] => {
                Self::Releases(tenant.parse().ok()?, site.parse().ok()?)
            }
            ["tenants", tenant, "publications", publication] => {
                Self::Publication(tenant.parse().ok()?, publication.parse().ok()?)
            }
            ["tenants", tenant, "publications", publication, "abandon"] => {
                Self::Abandon(tenant.parse().ok()?, publication.parse().ok()?)
            }
            _ => return None,
        };
        Some(route)
    }

    /// The methods that the route answers to.
    pub(crate) const fn methods(&self) -> &'static [Method] {
        match self {
            Self::Me
            | Self::Schemas
            | Self::Tenant(_)
            | Self::Members(_)
            | Self::Releases(..)
            | Self::Publication(..) => &[Method::Get],
            Self::Principals | Self::Tenants | Self::Revisions(..) | Self::Abandon(..) => {
                &[Method::Post]
            }
            Self::Hostname(_) | Self::Member(..) | Self::Ready(..) => &[Method::Put],
            Self::Entries(_) | Self::Publications(..) => &[Method::Get, Method::Post],
            Self::Entry(..) => &[Method::Get],
        }
    }

    /// Whether a request to the route with this method carries a body.
    pub(crate) const fn takes_body(&self, method: Method) -> bool {
        !matches!(method, Method::Get) && !matches!(self, Self::Abandon(..))
    }

    /// Whether only the operator of the platform may use the route.
    pub(crate) const fn operator_only(&self) -> bool {
        matches!(self, Self::Principals | Self::Tenants | Self::Hostname(_))
    }

    /// The permission that a member needs for a route of a tenant with this
    /// method. `None` for a route that belongs to no tenant.
    ///
    /// The interface asks for it before it reads the body of a request, so
    /// that a request that will be refused is refused unread. It is not
    /// what protects the data: every use case asks for its permission
    /// itself, and a test holds the two to the same answer.
    pub(crate) const fn permission(&self, method: Method) -> Option<Permission> {
        Some(match (self, method) {
            (Self::Tenant(_), _) => Permission::TenantRead,
            (Self::Members(_), _) => Permission::MembersRead,
            (Self::Member(..), _) => Permission::MembersManage,
            (Self::Entries(_), Method::Get) | (Self::Entry(..), _) => Permission::ContentRead,
            (Self::Entries(_), _) | (Self::Revisions(..), _) => Permission::ContentWrite,
            (Self::Ready(..), _) => Permission::ContentMarkReady,
            (Self::Publications(..), Method::Get)
            | (Self::Releases(..), _)
            | (Self::Publication(..), _) => Permission::PublicationRead,
            (Self::Publications(..), _) | (Self::Abandon(..), _) => Permission::PublicationRequest,
            (
                Self::Me | Self::Schemas | Self::Principals | Self::Tenants | Self::Hostname(_),
                _,
            ) => {
                return None;
            }
        })
    }

    /// The tenant that the route belongs to, if it belongs to one.
    pub(crate) const fn tenant(&self) -> Option<TenantId> {
        match self {
            Self::Me | Self::Schemas | Self::Principals | Self::Tenants | Self::Hostname(_) => None,
            Self::Tenant(tenant)
            | Self::Members(tenant)
            | Self::Member(tenant, _)
            | Self::Entries(tenant)
            | Self::Entry(tenant, _)
            | Self::Revisions(tenant, _)
            | Self::Ready(tenant, _)
            | Self::Publications(tenant, _)
            | Self::Releases(tenant, _)
            | Self::Publication(tenant, _)
            | Self::Abandon(tenant, _) => Some(*tenant),
        }
    }
}
