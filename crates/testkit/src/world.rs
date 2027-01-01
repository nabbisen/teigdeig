//! All ports together.
//!
//! A world has the two databases, the bucket, a clock that moves one
//! millisecond with every reading, and random numbers that count upward.
//! Nothing in it depends on the machine or on the moment, so a test that
//! fails fails again in the same way.

use std::cell::Cell;
use std::rc::Rc;

use teigdeig_app::access::Sealed;
use teigdeig_app::ports::{Placement, Ports};
use teigdeig_app::statements::Scope;
use teigdeig_core::id::PrincipalId;
use teigdeig_core::time::Timestamp;

use crate::bucket::MemoryBucket;
use crate::faults::Faults;
use crate::sqlite::SqliteDatabase;

/// The first reading of a world's clock: 2027-01-01T00:00:00Z.
pub const START_MILLIS: i64 = 1_798_761_600_000;

/// All ports of the use cases, in memory.
pub struct World {
    pub registry: SqliteDatabase,
    pub tenant_data: SqliteDatabase,
    pub bucket: MemoryBucket,
    pub faults: Rc<Faults>,
    /// The principal that the configuration of this world names as the
    /// operator.
    pub operator: Option<PrincipalId>,
    clock: Cell<i64>,
    random: Cell<u128>,
}

impl World {
    /// A new, empty world.
    ///
    /// # Errors
    ///
    /// Fails when a migration does not apply.
    pub fn new() -> Result<Self, rusqlite::Error> {
        let faults = Rc::new(Faults::default());
        Ok(Self {
            registry: SqliteDatabase::new(Scope::Registry, Rc::clone(&faults))?,
            tenant_data: SqliteDatabase::new(Scope::TenantData, Rc::clone(&faults))?,
            bucket: MemoryBucket::new(Rc::clone(&faults)),
            faults,
            operator: Some(PrincipalId::from_parts(Timestamp::EPOCH, 0)),
            clock: Cell::new(START_MILLIS),
            random: Cell::new(1),
        })
    }
}

impl Ports for World {
    type Sql = SqliteDatabase;
    type Bucket = MemoryBucket;

    fn registry(&self) -> Sealed<'_, Self, SqliteDatabase> {
        Sealed::new(self, &self.registry)
    }

    fn tenant_database(&self, placement: Placement) -> Sealed<'_, Self, SqliteDatabase> {
        match placement {
            Placement::Shared => Sealed::new(self, &self.tenant_data),
        }
    }

    fn published(&self) -> Sealed<'_, Self, MemoryBucket> {
        Sealed::new(self, &self.bucket)
    }

    fn operator(&self) -> Sealed<'_, Self, Option<PrincipalId>> {
        Sealed::new(self, &self.operator)
    }

    fn now(&self) -> Timestamp {
        let millis = self.clock.get();
        self.clock.set(millis + 1);
        Timestamp::from_millis(millis).unwrap_or(Timestamp::EPOCH)
    }

    fn random(&self) -> u128 {
        let number = self.random.get();
        self.random.set(number + 1);
        number
    }
}
