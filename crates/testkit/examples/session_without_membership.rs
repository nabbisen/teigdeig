//! code: E0624
//! message: associated function `new` is private
//!
//! Must not compile. A session of a tenant is made where the registry was
//! asked about the membership. Its constructor is private to the crate of the
//! use cases, so no other code can open the data of a tenant.

use teigdeig_app::ports::Placement;
use teigdeig_app::tenant_data::TenantSession;
use teigdeig_core::authz::TenantAccess;

fn forge(access: TenantAccess) -> TenantSession {
    TenantSession::new(access, Placement::Shared) //~ error
}

fn main() {
    let _ = forge;
}
