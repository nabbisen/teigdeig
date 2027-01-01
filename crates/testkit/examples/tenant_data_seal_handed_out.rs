//! code: E0308
//! message: mismatched types
//!
//! Must not compile. A seal names in its type the ports that made it, so an
//! implementation of `Ports` that wraps other ports cannot hand out their
//! database of tenant data as its own, and so answer for the rest with stores
//! of its own beside it.

use teigdeig_app::access::Sealed;
use teigdeig_app::ports::{Placement, Ports};
use teigdeig_core::id::PrincipalId;
use teigdeig_core::time::Timestamp;

/// Ports of one's own, which try to lend a store of the real ones.
struct Borrowed<'a, P: Ports> {
    real: &'a P,
    operator: Option<PrincipalId>,
    database: P::Sql,
    bucket: P::Bucket,
}

impl<P: Ports> Ports for Borrowed<'_, P> {
    type Sql = P::Sql;
    type Bucket = P::Bucket;

    fn registry(&self) -> Sealed<'_, Self, P::Sql> {
        Sealed::new(self, &self.database)
    }

    fn tenant_database(&self, placement: Placement) -> Sealed<'_, Self, P::Sql> {
        self.real.tenant_database(placement) //~ error
    }

    fn published(&self) -> Sealed<'_, Self, P::Bucket> {
        Sealed::new(self, &self.bucket)
    }

    fn operator(&self) -> Sealed<'_, Self, Option<PrincipalId>> {
        Sealed::new(self, &self.operator)
    }

    fn now(&self) -> Timestamp {
        self.real.now()
    }

    fn random(&self) -> u128 {
        self.real.random()
    }
}

fn main() {}
