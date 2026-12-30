//! Permissions, roles and proofs of access (decision record 0010).
//!
//! Code asks for a [`Permission`] and never for a role. A [`Role`] is a named
//! set of permissions, defined in one table in this module.
//!
//! What a principal may do in a tenant is a value, [`TenantAccess`], that
//! only [`authorize`] can make. This module decides; it reads nothing. That
//! the membership which it was given is the one that the registry holds is
//! the business of the code that asked: in `teigdeig-app` one function reads
//! the registry and authorizes, and only what it returns opens a tenant's
//! data.

use core::fmt;

use crate::id::{PrincipalId, TenantId};

#[cfg(test)]
mod tests;

/// One kind of action inside a tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {
    /// See the tenant, its sites and their hostnames.
    TenantRead,
    /// See who the members are.
    MembersRead,
    /// Add members and change their roles.
    MembersManage,
    /// Read entries and their revisions, published or not.
    ContentRead,
    /// Create entries and save revisions.
    ContentWrite,
    /// Decide which revision of an entry the next release contains.
    ContentMarkReady,
    /// See publications and releases.
    PublicationRead,
    /// Publish, and go back to an earlier release.
    PublicationRequest,
}

impl Permission {
    /// Every permission.
    pub const ALL: [Self; 8] = [
        Self::TenantRead,
        Self::MembersRead,
        Self::MembersManage,
        Self::ContentRead,
        Self::ContentWrite,
        Self::ContentMarkReady,
        Self::PublicationRead,
        Self::PublicationRequest,
    ];

    /// The name of the permission in messages and documents.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::TenantRead => "tenant.read",
            Self::MembersRead => "members.read",
            Self::MembersManage => "members.manage",
            Self::ContentRead => "content.read",
            Self::ContentWrite => "content.write",
            Self::ContentMarkReady => "content.mark-ready",
            Self::PublicationRead => "publication.read",
            Self::PublicationRequest => "publication.request",
        }
    }

    /// Whether using the permission changes anything. A suspended tenant
    /// can be read and cannot be changed.
    #[must_use]
    pub const fn changes_state(self) -> bool {
        matches!(
            self,
            Self::MembersManage
                | Self::ContentWrite
                | Self::ContentMarkReady
                | Self::PublicationRequest
        )
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A named set of permissions. The four roles are provisional: which roles
/// the product ships is an open decision, and this table is the only place
/// that changes when it is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// Everything, including the members.
    Owner,
    /// Writes content. Does not decide what is published.
    Editor,
    /// Decides what is published, and publishes. Does not write content.
    Publisher,
    /// Reads.
    Viewer,
}

const VIEWER: &[Permission] = &[
    Permission::TenantRead,
    Permission::ContentRead,
    Permission::PublicationRead,
];
const EDITOR: &[Permission] = &[
    Permission::TenantRead,
    Permission::ContentRead,
    Permission::ContentWrite,
    Permission::PublicationRead,
];
const PUBLISHER: &[Permission] = &[
    Permission::TenantRead,
    Permission::ContentRead,
    Permission::ContentMarkReady,
    Permission::PublicationRead,
    Permission::PublicationRequest,
];

impl Role {
    /// Every role.
    pub const ALL: [Self; 4] = [Self::Owner, Self::Editor, Self::Publisher, Self::Viewer];

    /// The name of the role, as it is stored and shown.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Editor => "editor",
            Self::Publisher => "publisher",
            Self::Viewer => "viewer",
        }
    }

    /// Reads the name of a role. An unknown name is no role at all.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.name() == name)
    }

    /// The permissions of the role.
    #[must_use]
    pub const fn permissions(self) -> &'static [Permission] {
        match self {
            Self::Owner => &Permission::ALL,
            Self::Editor => EDITOR,
            Self::Publisher => PUBLISHER,
            Self::Viewer => VIEWER,
        }
    }

    /// Whether the role has the permission.
    #[must_use]
    pub fn allows(self, permission: Permission) -> bool {
        self.permissions().contains(&permission)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Whether a tenant can be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantState {
    /// The tenant works normally.
    Active,
    /// The tenant can be read by its members and cannot be changed.
    Suspended,
}

impl TenantState {
    /// The name of the state, as it is stored and shown.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    /// Reads the name of a state.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Active, Self::Suspended]
            .into_iter()
            .find(|state| state.name() == name)
    }
}

/// The fact that a principal has a role in a tenant, as the registry
/// records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Membership {
    pub tenant: TenantId,
    pub principal: PrincipalId,
    pub role: Role,
}

/// Why a request is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The principal is not a member of the tenant, or there is no such
    /// tenant. The two are deliberately the same refusal: a stranger must
    /// not learn which tenants exist.
    NotFound,
    /// The principal is a member, and the role does not have the permission.
    Forbidden(Permission),
    /// The tenant is suspended and the permission would change something.
    Suspended,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("not found"),
            Self::Forbidden(permission) => {
                write!(f, "the role does not have the permission {permission}")
            }
            Self::Suspended => f.write_str("the tenant is suspended and cannot be changed"),
        }
    }
}

impl std::error::Error for Refusal {}

/// What a principal may do in a tenant: the decision of [`authorize`].
///
/// The fields are private and the only constructor is [`authorize`], so a
/// value of this type exists only where the decision was made, and it
/// cannot be changed afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantAccess {
    tenant: TenantId,
    principal: PrincipalId,
    role: Role,
    state: TenantState,
}

/// Decides whether `principal` may act in `tenant`.
///
/// `membership` is what the registry returned for this tenant and this
/// principal. It is checked again here: a membership of another tenant or of
/// another principal is no membership.
pub fn authorize(
    tenant: TenantId,
    state: TenantState,
    principal: PrincipalId,
    membership: Option<Membership>,
) -> Result<TenantAccess, Refusal> {
    match membership {
        Some(found) if found.tenant == tenant && found.principal == principal => Ok(TenantAccess {
            tenant,
            principal,
            role: found.role,
            state,
        }),
        _ => Err(Refusal::NotFound),
    }
}

impl TenantAccess {
    /// The tenant that this proof is for.
    #[must_use]
    pub const fn tenant(&self) -> TenantId {
        self.tenant
    }

    /// The principal that this proof is for.
    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.principal
    }

    /// The role of the principal in the tenant.
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// Refuses unless the role has the permission and the state of the
    /// tenant allows its use.
    pub fn require(&self, permission: Permission) -> Result<(), Refusal> {
        if !self.role.allows(permission) {
            return Err(Refusal::Forbidden(permission));
        }
        if self.state == TenantState::Suspended && permission.changes_state() {
            return Err(Refusal::Suspended);
        }
        Ok(())
    }

    /// The permissions that can be used now: those of the role, without
    /// the ones that the state of the tenant takes away.
    pub fn permissions(&self) -> impl Iterator<Item = Permission> + '_ {
        Permission::ALL
            .into_iter()
            .filter(|permission| self.require(*permission).is_ok())
    }
}

/// The decision that a principal is the platform operator.
///
/// An operator's permissions cover the registry: creating principals and
/// tenants, binding hostnames, seeding members. They include no permission
/// on content, and an operator is not a member of any tenant.
///
/// The only constructor is [`authorize_operator`], which is called where a
/// request signs in and nowhere else; a check of the `policy` gate holds
/// the code to that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorAccess {
    principal: PrincipalId,
}

/// Decides whether `principal` is the platform operator that the
/// configuration names.
pub fn authorize_operator(
    principal: PrincipalId,
    configured: Option<PrincipalId>,
) -> Result<OperatorAccess, Refusal> {
    if configured == Some(principal) {
        Ok(OperatorAccess { principal })
    } else {
        Err(Refusal::NotFound)
    }
}

impl OperatorAccess {
    /// The operator.
    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.principal
    }
}
