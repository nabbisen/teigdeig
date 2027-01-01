//! Everything that the use cases need, from the runtime.

use teigdeig_api::ConfigError;
use teigdeig_app::access::Sealed;
use teigdeig_app::ports::{Placement, Ports};
use teigdeig_core::id::PrincipalId;
use teigdeig_core::time::Timestamp;
use teigdeig_worker_adapters::bucket::Published;
use teigdeig_worker_adapters::database::Database;
use teigdeig_worker_adapters::runtime;
use worker::{Env, console_error};

/// The names of the bindings.
pub(crate) const REGISTRY: &str = "REGISTRY";
pub(crate) const TENANT_DATA: &str = "TENANT_DATA";
pub(crate) const PUBLISHED: &str = "PUBLISHED";

pub(crate) struct Platform {
    registry: Database,
    tenant_data: Database,
    published: Published,
    /// The principal that the configuration names as the operator.
    operator: Option<PrincipalId>,
}

impl Platform {
    /// Finds the bindings, and tries the clock and the random generator
    /// once. A Worker that lacks one of them answers no request: an
    /// identifier is never made of a time or a number that is made up.
    pub(crate) fn new(env: &Env, operator: Option<PrincipalId>) -> Result<Self, ConfigError> {
        if runtime::now().is_none() {
            return Err(ConfigError::Runtime("clock"));
        }
        if runtime::random().is_none() {
            return Err(ConfigError::Runtime("random generator"));
        }
        Ok(Self {
            registry: Database::bound(env, REGISTRY).ok_or(ConfigError::Binding(REGISTRY))?,
            tenant_data: Database::bound(env, TENANT_DATA)
                .ok_or(ConfigError::Binding(TENANT_DATA))?,
            published: Published::bound(env, PUBLISHED).ok_or(ConfigError::Binding(PUBLISHED))?,
            operator,
        })
    }
}

impl Ports for Platform {
    type Sql = Database;
    type Bucket = Published;

    fn registry(&self) -> Sealed<'_, Self, Database> {
        Sealed::new(self, &self.registry)
    }

    fn tenant_database(&self, placement: Placement) -> Sealed<'_, Self, Database> {
        match placement {
            Placement::Shared => Sealed::new(self, &self.tenant_data),
        }
    }

    fn published(&self) -> Sealed<'_, Self, Published> {
        Sealed::new(self, &self.published)
    }

    fn operator(&self) -> Sealed<'_, Self, Option<PrincipalId>> {
        Sealed::new(self, &self.operator)
    }

    fn now(&self) -> Timestamp {
        // The clock was read when this request began. Should it fail now,
        // the time is the earliest there is, which sorts before everything
        // and is plain to see, and the log says so.
        runtime::now().unwrap_or_else(|| {
            console_error!("studio: the clock of the runtime could not be read");
            Timestamp::EPOCH
        })
    }

    fn random(&self) -> u128 {
        // The generator was tried when this request began. Should it fail
        // now, a second identifier of the same millisecond is refused by
        // the key of its table, and not made twice.
        runtime::random().unwrap_or_else(|| {
            console_error!("studio: the random generator of the runtime failed");
            0
        })
    }
}
