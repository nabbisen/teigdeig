//! code: E0451
//! message: of struct `TenantSession` are private
//!
//! Must not compile. A session of a tenant is made where the registry was
//! asked about the membership. Its fields are private to one module of the
//! use cases, so no other code can put one together, around ports of its
//! choice or around a proof that it made itself.

use teigdeig_app::access::TenantSession;
use teigdeig_app::ports::{Placement, Ports};
use teigdeig_core::authz::TenantAccess;

fn forge<P: Ports>(ports: &P, access: TenantAccess) -> TenantSession<'_, P> {
    TenantSession {
        ports,                        //~ error
        access,                       //~ error
        placement: Placement::Shared, //~ error
    }
}

fn main() {}
