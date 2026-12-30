//! The adapters, as the contracts of the ports ask for them.

use teigdeig_app::ports::{Outcome, SqlError, SqlValue};
use teigdeig_port_contracts::bucket::PastThePort;
use teigdeig_port_contracts::report::Report;
use teigdeig_port_contracts::sql::{SqlText, kind};
use teigdeig_worker_adapters::database::{Database, classified};

/// The SQL port on D1, one level below the port: the adapter's own way of
/// running SQL as text, which its two calls of the port are.
pub(crate) struct OnD1<'a>(pub(crate) &'a Database);

impl SqlText for OnD1<'_> {
    async fn run_texts(
        &self,
        statements: &[(&str, &[SqlValue])],
    ) -> Result<Vec<Outcome>, SqlError> {
        self.0.execute_text(statements).await
    }
}

/// The bucket as the runtime hands it out, past the adapter: to put
/// objects there that the adapter would never write.
pub(crate) struct PastTheAdapter<'a>(pub(crate) &'a worker::Bucket);

impl PastThePort for PastTheAdapter<'_> {
    async fn put_without_digest(&self, key: &str, body: Vec<u8>) -> Result<(), String> {
        self.0
            .put(key, body)
            .execute()
            .await
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    async fn remove(&self, key: &str) -> Result<(), String> {
        self.0.delete(key).await.map_err(|error| error.to_string())
    }
}

/// What errors of D1 say, and what they are for a caller. The first two
/// are texts that the local runtime gave; the others are what the platform
/// is documented to say when it cannot be reached.
const SAID: [(&str, &str); 5] = [
    (
        "D1_ERROR: UNIQUE constraint failed: tenants.slug: SQLITE_CONSTRAINT",
        "constraint",
    ),
    ("D1_ERROR: no such table: tenants: SQLITE_ERROR", "broken"),
    ("D1_ERROR: Network connection lost.", "unavailable"),
    (
        "D1 DB is overloaded. Requests queued for too long.",
        "unavailable",
    ),
    ("", "unavailable"),
];

/// The one thing that this adapter decides by itself: what an error is,
/// from what it says. A database that fails cannot be had in the local
/// runtime, so the decision is asked for directly.
pub(crate) fn check_what_errors_say(report: &mut Report) {
    report.about("sql");
    let said: Vec<&str> = SAID
        .iter()
        .map(|(text, _)| kind::<()>(&Err(classified((*text).to_owned()))))
        .collect();
    let promised: Vec<&str> = SAID.iter().map(|(_, promised)| *promised).collect();
    report.same(
        "what an error says decides what it is, and one that says nothing known may be tried again",
        &said,
        &promised,
    );
}
