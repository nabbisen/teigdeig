//! What gives access to a store (decision record 0020): the seal in which a
//! store comes out of the ports, and the two sessions, a tenant's and the
//! operator's, each with the function that opens it.
//!
//! All of it is here and nothing else is. The fields are private to this
//! module, so nothing outside it puts a session together or takes a store
//! out of a seal past `Sealed::open`, which nothing outside this crate can
//! call. The `policy` gate holds the digest of this file: a change here is a
//! change of that check too.
//!
//! A store comes out of the ports sealed, as a [`Sealed`]. The seal names in
//! its type the implementation of [`Ports`] that made it, so that one
//! implementation cannot hand out, as its own, the seal that another one
//! made. Only this crate opens a seal, so that whoever holds the ports, as
//! the interface and a Worker do, cannot reach into a store.
//!
//! A session carries the ports that it was opened on, and a use case takes
//! the session and no ports beside it: a session opened on ports of
//! somebody's own making reaches the stores of those ports and no others.
//!
//! The test kit has examples of these attempts, which the compiler has to
//! refuse.

use core::fmt;
use core::marker::PhantomData;

use teigdeig_core::authz::{
    Membership, OperatorAccess, Permission, Refusal, TenantAccess, authorize, authorize_operator,
};
use teigdeig_core::id::{PrincipalId, TenantId};

use crate::error::AppError;
use crate::ports::{Placement, Ports};
use crate::registry;

/// A store of the ports `P`, which only the use cases can open.
pub struct Sealed<'p, P: ?Sized, S> {
    store: &'p S,
    ports: PhantomData<&'p P>,
}

impl<'p, P: Ports + ?Sized, S> Sealed<'p, P, S> {
    /// Seals a store of these ports. An implementation of [`Ports`] does
    /// this, to hand out a store that it holds.
    #[must_use]
    pub fn new(_ports: &'p P, store: &'p S) -> Self {
        Self {
            store,
            ports: PhantomData,
        }
    }

    /// The store. Nothing outside this crate can ask for it.
    pub(crate) fn open(self) -> &'p S {
        self.store
    }
}

/// A principal who is a member of a tenant, on the ports whose registry said
/// so: what the member may do, and where the data of the tenant lives.
///
/// Made by [`open_session`] and nowhere else. Every use case of a tenant
/// takes one, and nothing else opens the data of a tenant.
pub struct TenantSession<'p, P: ?Sized> {
    ports: &'p P,
    access: TenantAccess,
    placement: Placement,
}

impl<'p, P: Ports + ?Sized> TenantSession<'p, P> {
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

    /// The ports that the session was opened on.
    pub(crate) const fn ports(&self) -> &'p P {
        self.ports
    }

    /// Where the data of the tenant lives.
    pub(crate) const fn placement(&self) -> Placement {
        self.placement
    }
}

/// What the session is for, without the ports.
impl<P: ?Sized> fmt::Debug for TenantSession<'_, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TenantSession")
            .field("access", &self.access)
            .field("placement", &self.placement)
            .finish_non_exhaustive()
    }
}

/// Asks the registry whether a principal is a member of a tenant, and opens
/// a session if it is.
///
/// This is the one place where a tenant's session is made, and the one place
/// that calls [`authorize`]: what it decides on is what the registry of
/// these ports holds at this moment, and nothing that a caller could bring
/// along.
///
/// A tenant that does not exist and a tenant that the principal is not a
/// member of are the same refusal, found by the same statement (decision
/// record 0010).
pub async fn open_session<P: Ports>(
    ports: &P,
    principal: PrincipalId,
    tenant: TenantId,
) -> Result<TenantSession<'_, P>, AppError> {
    let (state, placement, role) = registry::session(ports.registry().open(), tenant, principal)
        .await?
        .ok_or_else(AppError::not_found)?;
    let membership = Membership {
        tenant,
        principal,
        role,
    };
    let access = authorize(tenant, state, principal, Some(membership))?;
    Ok(TenantSession {
        ports,
        access,
        placement,
    })
}

/// The operator of the platform, on the ports whose configuration names them.
///
/// Made by [`open_operator`] and nowhere else. Every use case of the operator
/// takes one. It opens no tenant: an operator is a member of none.
pub struct OperatorSession<'p, P: ?Sized> {
    ports: &'p P,
    access: OperatorAccess,
}

impl<'p, P: Ports + ?Sized> OperatorSession<'p, P> {
    /// The operator.
    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.access.principal()
    }

    /// The ports that the session was opened on.
    pub(crate) const fn ports(&self) -> &'p P {
        self.ports
    }
}

/// Who the operator is, without the ports.
impl<P: ?Sized> fmt::Debug for OperatorSession<'_, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OperatorSession")
            .field("access", &self.access)
            .finish_non_exhaustive()
    }
}

/// Compares a principal with the one that the ports name as the operator,
/// and opens the operator's session if they are the same.
///
/// This is the one place where the operator's session is made, and the one
/// place that calls [`authorize_operator`].
///
/// # Errors
///
/// Refuses, as not found, a principal that is not the operator, and every
/// principal where the ports name no operator.
pub fn open_operator<P: Ports>(
    ports: &P,
    principal: PrincipalId,
) -> Result<OperatorSession<'_, P>, Refusal> {
    let access = authorize_operator(principal, *ports.operator().open())?;
    Ok(OperatorSession { ports, access })
}
